//! What a phone's requests do on this desktop: the same engine and store
//! the desktop's own window drives.
//!
//! A phone lists the root sessions, reads a transcript page, follows what it
//! opened, prompts a session (queued behind a running turn, in the session's
//! directory with its agent and model), answers or dismisses a question the
//! engine holds, decides a held permission and stops a run. It never starts,
//! deletes, forks or reverts a session, and never reaches anything the
//! engine does not hold for a person to answer.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::engine::run::{Engine, PromptInput, Reply, RunStatus};
use systemprompt::engine::store::{MessageId, SessionId};
use systemprompt::identifiers::engine::{PermissionId, QuestionId};
use systemprompt::models::session::run::Delivery;
use systemprompt::models::session::{MessagePage, Session};

use super::access::PAGE_LIMIT;
use super::follow::{permission, question, status};
use super::wire::{DeskAnswer, DeskEntry, DeskEvent, DeskPage, DeskRefusal, DeskReply, PhoneOp};

const fn refused(reason: DeskRefusal) -> DeskAnswer {
    DeskAnswer::Refused { reason }
}

/// The engine a phone's requests run on, and the name the desktop shows.
#[derive(Debug, Clone)]
pub struct DeskOps {
    pub engine: Engine,
    pub name: String,
}

impl DeskOps {
    fn root_sessions(&self) -> Vec<Session> {
        let store = self.engine.store();
        let projects = match store.list_projects() {
            Ok(projects) => projects,
            Err(error) => {
                tracing::warn!(%error, "the projects could not be read for a phone");
                return Vec::new();
            },
        };
        projects
            .iter()
            .filter_map(|project| store.root_sessions(&project.id, false).ok())
            .flatten()
            .collect()
    }

    pub fn snapshot(&self) -> Vec<DeskEvent> {
        let mut events = vec![
            DeskEvent::Reset,
            DeskEvent::DesktopNamed {
                name: self.name.clone(),
            },
        ];
        for session in self.root_sessions() {
            let run = self.engine.status(&session.id);
            let id = session.id.clone();
            events.push(DeskEvent::SessionUpdated {
                session: Box::new(session),
            });
            if run != RunStatus::Idle {
                events.push(status(&id, &run));
            }
        }
        events.extend(self.engine.pending_permissions().iter().map(permission));
        events.extend(self.engine.pending_questions().iter().map(question));
        events
    }

    fn root(&self, id: &SessionId) -> Option<Session> {
        match self.engine.store().get_session(id) {
            Ok(Some(session)) if !session.is_child() => Some(session),
            Ok(_) => None,
            Err(error) => {
                tracing::warn!(%error, session = %id, "a session could not be read for a phone");
                None
            },
        }
    }

    pub fn page(
        &self,
        session_id: &SessionId,
        before: Option<MessageId>,
        limit: usize,
    ) -> Option<DeskPage> {
        self.root(session_id)?;
        let window = MessagePage {
            before,
            limit: Some(limit.saturating_add(1)),
        };
        let mut messages = self.engine.store().messages(session_id, &window).ok()?;
        let more = messages.len() > limit;
        if more {
            messages.remove(0);
        }
        Some(DeskPage {
            session_id: session_id.clone(),
            messages: messages.into_iter().map(DeskEntry::from).collect(),
            more,
        })
    }

    pub fn opened(&self, session_id: &SessionId) -> Vec<DeskEvent> {
        let Some(page) = self.page(session_id, None, PAGE_LIMIT) else {
            return Vec::new();
        };
        let mut events = Vec::new();
        for entry in page.messages {
            events.push(DeskEvent::MessageUpdated {
                message: entry.message,
            });
            events.extend(entry.parts.into_iter().map(|part| DeskEvent::PartUpdated {
                part: Box::new(part),
            }));
        }
        events
    }

    pub async fn act(&self, op: &PhoneOp) -> DeskAnswer {
        match op {
            PhoneOp::Sync => DeskAnswer::Done,
            PhoneOp::Open { session_id } => self
                .root(session_id)
                .map_or(refused(DeskRefusal::UnknownSession), |_| DeskAnswer::Done),
            PhoneOp::Prompt { session_id, text } => self.prompt(session_id, text).await,
            PhoneOp::Answer {
                question_id,
                answers,
            } => self.answer(question_id, Some(answers.clone())),
            PhoneOp::Dismiss { question_id } => self.answer(question_id, None),
            PhoneOp::Decide {
                permission_id,
                reply,
            } => self.decide(permission_id, *reply),
            PhoneOp::Stop { session_id } => self.stop(session_id),
        }
    }

    async fn prompt(&self, session_id: &SessionId, text: &str) -> DeskAnswer {
        let Some(session) = self.root(session_id) else {
            return refused(DeskRefusal::UnknownSession);
        };
        if text.trim().is_empty() {
            return refused(DeskRefusal::UnknownRequest);
        }
        let input = PromptInput {
            session_id: session.id,
            directory: session.directory,
            text: text.to_owned(),
            attachments: Vec::new(),
            agent: session.agent,
            model: session.model,
            delivery: Delivery::Queue,
            form: None,
            effort: None,
        };
        match self.engine.prompt(input).await {
            Ok(_admitted) => DeskAnswer::Done,
            Err(error) => {
                tracing::info!(%error, session = %session_id, "a phone's prompt was not admitted");
                refused(DeskRefusal::Busy)
            },
        }
    }

    fn answer(&self, id: &QuestionId, answers: Option<Vec<Vec<String>>>) -> DeskAnswer {
        let held = self
            .engine
            .pending_questions()
            .iter()
            .any(|ask| &ask.id == id);
        if held && self.engine.answer_question(id, answers) {
            DeskAnswer::Done
        } else {
            refused(DeskRefusal::AlreadySettled)
        }
    }

    fn decide(&self, id: &PermissionId, reply: DeskReply) -> DeskAnswer {
        let reply = match reply {
            DeskReply::Once => Reply::Once,
            DeskReply::Always => Reply::Always,
            DeskReply::Reject => Reply::Reject { feedback: None },
            DeskReply::Closed => return refused(DeskRefusal::UnknownRequest),
        };
        let held = self
            .engine
            .pending_permissions()
            .iter()
            .any(|ask| &ask.id == id);
        if held && self.engine.reply_permission(id, reply) {
            DeskAnswer::Done
        } else {
            refused(DeskRefusal::AlreadySettled)
        }
    }

    fn stop(&self, session_id: &SessionId) -> DeskAnswer {
        if self.root(session_id).is_none() {
            return refused(DeskRefusal::UnknownSession);
        }
        if self.engine.abort(session_id) {
            DeskAnswer::Done
        } else {
            refused(DeskRefusal::AlreadySettled)
        }
    }
}
