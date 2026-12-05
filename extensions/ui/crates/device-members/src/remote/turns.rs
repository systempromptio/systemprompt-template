//! The turn milestones a following phone is told: a turn's end, a retry and
//! a finished subagent's report.
//!
//! The engine says only that a session went busy, retried or went idle, so
//! [`TurnTracker`] keeps what the phone model needs beside it: the last
//! message of each session, whether its turn failed, and which sessions are a
//! parent's subagents. A root session going idle after running ends its turn
//! ([`DeskEvent::TurnEnded`]); a retry names the message it retries
//! ([`DeskEvent::Retrying`]); a child session going idle reports to its parent
//! ([`DeskEvent::Reported`]).
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::{HashMap, HashSet};

use systemprompt::engine::run::{EngineEvent, RunStatus};
use systemprompt::engine::store::{Change, MessageId, SessionId};
use systemprompt::models::session::{MessageError, Session};

use super::wire::{DeskEvent, DeskOutcome, DeskReportSource, DeskReportState};

const FAILED: &str = "failed";

#[derive(Debug, Clone)]
struct Child {
    parent: SessionId,
    title: String,
}

/// What the follow loop keeps to tell a phone of turn milestones.
#[derive(Debug, Default)]
pub struct TurnTracker {
    running: HashSet<SessionId>,
    failed: HashSet<SessionId>,
    last: HashMap<SessionId, MessageId>,
    errors: HashMap<SessionId, MessageError>,
    children: HashMap<SessionId, Child>,
}

impl TurnTracker {
    pub fn observe(&mut self, change: &Change) {
        match change {
            Change::SessionCreated(session) | Change::SessionUpdated(session) => {
                self.session(session);
            },
            Change::MessageUpdated(message) => {
                let session = message.session_id().clone();
                match message.as_assistant().and_then(|reply| reply.error.clone()) {
                    Some(error) => self.errors.insert(session.clone(), error),
                    None => self.errors.remove(&session),
                };
                self.last.insert(session, message.id().clone());
            },
            _ => {},
        }
    }

    fn session(&mut self, session: &Session) {
        if let Some(parent) = session.parent_id.clone() {
            self.children.insert(
                session.id.clone(),
                Child {
                    parent,
                    title: session.title.clone(),
                },
            );
        }
    }

    pub fn on_engine(&mut self, event: &EngineEvent, at: i64) -> Option<DeskEvent> {
        match event {
            EngineEvent::Status { session, status } => self.status(session, status, at),
            EngineEvent::SessionError { session, .. } => {
                self.failed.insert(session.clone());
                None
            },
            _ => None,
        }
    }

    fn status(&mut self, session: &SessionId, status: &RunStatus, at: i64) -> Option<DeskEvent> {
        match status {
            RunStatus::Busy => {
                if self.running.insert(session.clone()) {
                    self.failed.remove(session);
                }
                None
            },
            RunStatus::Retry {
                attempt, message, ..
            } => {
                self.running.insert(session.clone());
                Some(DeskEvent::Retrying {
                    session_id: session.clone(),
                    message_id: self.last.get(session)?.clone(),
                    attempt: *attempt,
                    at,
                    message: message.clone(),
                })
            },
            RunStatus::Idle => {
                if !self.running.remove(session) {
                    return None;
                }
                let failed = self.failed.remove(session);
                Some(self.ended(session, failed, at))
            },
        }
    }

    fn ended(&self, session: &SessionId, failed: bool, at: i64) -> DeskEvent {
        if let Some(child) = self.children.get(session) {
            return DeskEvent::Reported {
                session_id: child.parent.clone(),
                after: self.last.get(&child.parent).cloned(),
                at,
                source: Some(DeskReportSource::Subagent {
                    session_id: session.clone(),
                }),
                state: if failed {
                    DeskReportState::Other(FAILED.to_owned())
                } else {
                    DeskReportState::Completed
                },
                text: child.title.clone(),
                description: None,
            };
        }
        let error = self.errors.get(session).cloned();
        DeskEvent::TurnEnded {
            session_id: session.clone(),
            after: self.last.get(session).cloned(),
            at,
            outcome: if failed || error.is_some() {
                DeskOutcome::Failed
            } else {
                DeskOutcome::Succeeded
            },
            error,
        }
    }
}
