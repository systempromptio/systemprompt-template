//! How the open session follows what streams in: its store changes and
//! engine events, settled into the transcript's rows a batch at a time.

use std::time::{SystemTime, UNIX_EPOCH};

use systemprompt_engine::run::EngineEvent;
use systemprompt_engine::store::Change;
use systemprompt_harness::client::screen::transcript::ModelEffect;
use systemprompt_ui_views::transcript::{Load, Source, TranscriptRows};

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
        let rows = TranscriptRows::build(Source {
            messages: open.visible(),
            records: &self.transcript.records,
            held: &self.transcript.held,
            now_ms: now_ms(),
            earlier: 0,
        });
        self.transcript.set_rows(rows);
        if open.loaded {
            self.transcript.load = Load::Ready;
        }
    }
}
