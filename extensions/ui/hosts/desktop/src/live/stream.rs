//! How the open session follows what streams in: its store changes and
//! engine events, settled into the transcript's rows a batch at a time.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use systemprompt_engine::run::EngineEvent;
use systemprompt_engine::store::Change;
use systemprompt_harness::client::screen::transcript::ModelEffect;
use systemprompt_models::session::{MessageWithParts, PartBody};
use systemprompt_ui_views::transcript::{Load, RowKind, Source, TranscriptRows};

use super::{Effect, LiveApp};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

impl LiveApp {
    pub(super) fn on_changes(&mut self, changes: &[Change]) {
        let mut effect = ModelEffect::Unchanged;
        for change in changes {
            match change {
                Change::SessionCreated(s) | Change::SessionUpdated(s)
                    if Some(&s.directory) == self.project.as_ref() =>
                {
                    self.sessions.upsert(s.as_ref().clone());
                },
                Change::SessionDeleted { id, .. } => {
                    self.sessions.remove(id);
                    self.drafts.forget(id);
                },
                _ => {},
            }
            self.reconcile_model(change);
            if let Some(open) = self.open.as_mut() {
                effect = effect.merge(open.apply_change(change));
            }
        }
        let deltas = changes
            .iter()
            .filter(|c| matches!(c, Change::PartDelta { .. }))
            .count();
        tracing::debug!(
            changes = changes.len(),
            deltas,
            ?effect,
            "store changes reach the open session"
        );
        self.settle(effect);
        self.follow_changes();
        super::destinations::governance::follow_decided(self, changes);
    }

    // Why: a model another client commits to the open session (the phone,
    // through the prompt API) replaces a different local choice, so the chip
    // shows the session's model (DynWork patch 6, `commit.reconciled`).
    fn reconcile_model(&mut self, change: &Change) {
        let (Change::SessionUpdated(session), Some(open)) = (change, self.open.as_ref()) else {
            return;
        };
        let before = open.session.as_ref().and_then(|s| s.model.as_ref());
        if session.id == open.id
            && session.model.is_some()
            && session.model.as_ref() != before
            && session.model != self.model
        {
            self.model = None;
        }
    }

    pub(super) fn on_events(&mut self, events: &[EngineEvent]) {
        let mut effect = ModelEffect::Unchanged;
        for event in events {
            match event {
                EngineEvent::Status { session, status } => {
                    self.statuses.insert(session.clone(), status.clone());
                    if self.current() == Some(session) {
                        self.follow_status(status);
                    }
                },
                EngineEvent::PermissionResolved { id, reply, .. } => {
                    let call = self.open.as_ref().and_then(|o| {
                        o.permissions
                            .iter()
                            .find(|a| &a.id == id)
                            .map(|a| a.call_id.as_str().to_owned())
                    });
                    if let Some(call) = call {
                        self.decided_elsewhere(&call, reply);
                    }
                },
                EngineEvent::QuestionResolved { id, .. } => {
                    let call = self.open.as_ref().and_then(|o| {
                        o.questions
                            .iter()
                            .find(|a| &a.id == id)
                            .map(|a| a.call_id.as_str().to_owned())
                    });
                    if let Some(call) = call {
                        self.question_elsewhere(&call);
                    }
                },
                EngineEvent::SessionError { session, error } if self.current() == Some(session) => {
                    self.composer.failed(error.message.clone());
                },
                EngineEvent::ModelsChanged => self.push(Effect::LoadModels),
                _ => {},
            }
            if let Some(open) = self.open.as_mut() {
                effect = effect.merge(open.apply_event(event));
            }
        }
        self.dock_pending();
        self.dock_questions();
        self.settle(effect);
    }

    fn settle(&mut self, effect: ModelEffect) {
        match effect {
            ModelEffect::Unchanged => {},
            ModelEffect::Changed => self.rebuild(),
            ModelEffect::Reload => {
                if let Some(id) = self.current().cloned() {
                    self.push(Effect::Load(id));
                }
            },
        }
    }

    // Why: the rows are core's, built from what is held now; the transcript
    // keeps the reader at the end on its own while they follow it, and the
    // view draws each batch as it lands, with no motion per token (N1).
    pub(super) fn rebuild(&mut self) {
        let Some(open) = self.open.as_ref() else {
            return;
        };
        let now = now_ms();
        note_first_tokens(&mut self.first_tokens, open.visible(), now);
        let rows = TranscriptRows::build(Source {
            messages: open.visible(),
            records: &self.transcript.records,
            held: &self.transcript.held,
            first_tokens: &self.first_tokens,
            now_ms: now,
            earlier: 0,
        });
        let thinking = rows.rows.iter().any(|row| {
            matches!(
                row.kind,
                RowKind::Reasoning {
                    streaming: true,
                    ..
                }
            )
        });
        if open.loaded {
            self.transcript.load = Load::Ready;
        }
        self.transcript.set_rows(rows);
        super::artifact::note_rows(self);
        if thinking && !self.thinking_tick {
            self.thinking_tick = true;
            self.push(Effect::TickThinking);
        }
    }
}

// Why: a reply's first token is the first batch that carries its text,
// reasoning or a tool call while it is still running, timed from core's
// stamp of the reply's start on the same clock; the batch is the window's
// grain, so the figure is when the token was drawn, not when it left the
// provider. A reply first seen already finished (read from history) gets
// no figure rather than a wrong one.
pub(super) fn note_first_tokens(
    seen: &mut BTreeMap<String, i64>,
    messages: &[MessageWithParts],
    now: i64,
) {
    for entry in messages {
        let Some(reply) = entry.message.as_assistant() else {
            continue;
        };
        if reply.completed_at.is_some() || seen.contains_key(reply.id.as_str()) {
            continue;
        }
        let begun = entry.parts.iter().any(|part| match &part.body {
            PartBody::Text { text, .. } | PartBody::Reasoning { text, .. } => !text.is_empty(),
            PartBody::Tool { .. } => true,
            _ => false,
        });
        if begun {
            seen.insert(
                reply.id.as_str().to_owned(),
                now.saturating_sub(reply.created_at).max(0),
            );
        }
    }
}
