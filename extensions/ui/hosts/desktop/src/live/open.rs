//! The open session as plain data, kept current from the store's change feed
//! and the engine's events with core's order-keeping transcript edits.
//!
//! Every fold says whether anything visible changed, or that the session can no
//! longer be trusted and must be read again.

use systemprompt_engine::run::{EngineEvent, PermissionAsk, RunStatus, SessionFailure};
use systemprompt_engine::store::{Change, SessionId};
use systemprompt_harness::client::screen::session_header::{HeaderState, header_state};
use systemprompt_harness::client::screen::transcript::{self, ModelEffect, remove_by};
use systemprompt_models::session::run::QuestionAsk;
use systemprompt_models::session::{MessageWithParts, PartBody, Session};

use super::effect::Loaded;

#[derive(Debug, Clone)]
pub struct OpenSession {
    pub id: SessionId,
    pub session: Option<Session>,
    pub messages: Vec<MessageWithParts>,
    pub status: RunStatus,
    pub permissions: Vec<PermissionAsk>,
    pub questions: Vec<QuestionAsk>,
    pub error: Option<SessionFailure>,
    pub loaded: bool,
    pub stale: bool,
    // Why: a read of the session is on its way, so no second one is asked
    // for until it lands.
    pub reading: bool,
}

impl OpenSession {
    #[must_use]
    pub const fn new(id: SessionId) -> Self {
        Self {
            id,
            session: None,
            messages: Vec::new(),
            status: RunStatus::Idle,
            permissions: Vec::new(),
            questions: Vec::new(),
            error: None,
            loaded: false,
            stale: false,
            reading: false,
        }
    }

    pub fn load(&mut self, loaded: Loaded) {
        let Loaded {
            session,
            mut messages,
            permissions,
            questions,
            status,
        } = loaded;
        messages.sort_by(|a, b| a.message.id().cmp(b.message.id()));
        for entry in &mut messages {
            entry.parts.sort_by(|a, b| a.id.cmp(&b.id));
        }
        if session.is_some() {
            self.session = session;
        }
        self.messages = messages;
        self.permissions = permissions
            .into_iter()
            .filter(|ask| ask.session == self.id)
            .collect();
        self.questions = questions
            .into_iter()
            .filter(|ask| ask.session == self.id)
            .collect();
        // Why: a read taken while the run goes on can miss or repeat a
        // delta committed around it, so the session is read once more when
        // the run goes idle.
        self.stale = self.reading && !matches!(status, RunStatus::Idle);
        self.reading = false;
        self.status = status;
        self.loaded = true;
    }

    // Why: what is held cannot take this change (a part of a message not
    // held, a delta for a part not held), so the session is read again now
    // and not when the run ends: the reply shows while it streams (NF-26).
    const fn read_again(&mut self) -> ModelEffect {
        self.stale = true;
        if self.reading {
            return ModelEffect::Unchanged;
        }
        self.reading = true;
        ModelEffect::Reload
    }

    // Why: the run is going and nothing of its reply can be drawn yet, which
    // is when the transcript shows a placeholder reply row (NF-25).
    #[must_use]
    pub fn awaiting_reply(&self) -> bool {
        let drawn = |body: &PartBody| {
            matches!(
                body,
                PartBody::Text { .. }
                    | PartBody::Reasoning { .. }
                    | PartBody::Tool { .. }
                    | PartBody::Subtask { .. }
            )
        };
        self.is_busy()
            && self.visible().last().is_none_or(|entry| {
                entry.message.as_user().is_some() || !entry.parts.iter().any(|p| drawn(&p.body))
            })
    }

    #[must_use]
    pub fn header(&self) -> HeaderState {
        header_state(
            self.loaded,
            self.session.as_ref(),
            &self.status,
            self.error.is_some(),
        )
    }

    #[must_use]
    pub const fn is_busy(&self) -> bool {
        !matches!(self.status, RunStatus::Idle)
    }

    // Why: a revert hides every message from its marker on.
    #[must_use]
    pub fn visible(&self) -> &[MessageWithParts] {
        let Some(marker) = self.session.as_ref().and_then(|s| s.revert.as_ref()) else {
            return &self.messages;
        };
        let end = self
            .messages
            .partition_point(|entry| entry.message.id() < &marker.message_id);
        &self.messages[..end]
    }

    pub fn apply_change(&mut self, change: &Change) -> ModelEffect {
        if change.session_id() != Some(&self.id) {
            return ModelEffect::Unchanged;
        }
        match change {
            Change::SessionCreated(session) | Change::SessionUpdated(session) => {
                self.session = Some(session.as_ref().clone());
                ModelEffect::Changed
            },
            Change::SessionDeleted { .. } => {
                self.session = None;
                self.status = RunStatus::Idle;
                self.permissions.clear();
                self.questions.clear();
                ModelEffect::Changed
            },
            Change::MessageUpdated(message) => {
                transcript::upsert_message(&mut self.messages, message)
            },
            Change::MessageRemoved { message_id, .. } => {
                transcript::remove_message(&mut self.messages, message_id)
            },
            Change::PartUpdated(part) => match transcript::upsert_part(&mut self.messages, part) {
                ModelEffect::Reload => self.read_again(),
                effect => effect,
            },
            Change::PartRemoved {
                message_id,
                part_id,
                ..
            } => transcript::remove_part(&mut self.messages, message_id, part_id),
            Change::PartDelta {
                message_id,
                part_id,
                delta,
                ..
            } => transcript::append_delta(&mut self.messages, message_id, part_id, delta)
                .unwrap_or_else(|| self.read_again()),
            // Why: an artifact is the working pane's, which follows it in
            // `work::on_change`; the transcript is not changed by it.
            Change::TodosUpdated { .. }
            | Change::ProjectUpdated(_)
            | Change::ProjectDeleted { .. }
            | Change::ArtifactUpdated(_)
            | Change::ArtifactRemoved { .. } => ModelEffect::Unchanged,
        }
    }

    pub fn apply_event(&mut self, event: &EngineEvent) -> ModelEffect {
        match event {
            EngineEvent::Status { session, status } if session == &self.id => {
                if &self.status == status {
                    return ModelEffect::Unchanged;
                }
                self.status = status.clone();
                if matches!(status, RunStatus::Busy) {
                    self.error = None;
                }
                if matches!(status, RunStatus::Idle) && self.stale {
                    self.reading = true;
                    ModelEffect::Reload
                } else {
                    ModelEffect::Changed
                }
            },
            EngineEvent::PermissionAsked(ask) if ask.session == self.id => {
                if self.permissions.iter().any(|held| held.id == ask.id) {
                    return ModelEffect::Unchanged;
                }
                self.permissions.push(ask.as_ref().clone());
                ModelEffect::Changed
            },
            EngineEvent::PermissionResolved { id, session, .. } if session == &self.id => {
                remove_by(&mut self.permissions, |ask| &ask.id == id)
            },
            EngineEvent::QuestionAsked(ask) if ask.session == self.id => {
                if self.questions.iter().any(|held| held.id == ask.id) {
                    return ModelEffect::Unchanged;
                }
                self.questions.push(ask.clone());
                ModelEffect::Changed
            },
            EngineEvent::QuestionResolved { id, session, .. } if session == &self.id => {
                remove_by(&mut self.questions, |ask| &ask.id == id)
            },
            EngineEvent::SessionError { session, error } if session == &self.id => {
                self.error = Some(error.clone());
                ModelEffect::Changed
            },
            _ => ModelEffect::Unchanged,
        }
    }

    #[must_use]
    pub fn permission(&self, call: &str) -> Option<&PermissionAsk> {
        self.permissions
            .iter()
            .find(|ask| ask.call_id.as_str() == call)
    }

    #[must_use]
    pub fn question(&self, call: &str) -> Option<&QuestionAsk> {
        self.questions
            .iter()
            .find(|ask| ask.call_id.as_str() == call)
    }
}
