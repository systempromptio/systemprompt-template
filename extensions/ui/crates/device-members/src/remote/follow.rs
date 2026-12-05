//! The engine's changes and events as a following phone sees them.
//!
//! Every root session's record and run status reach every phone; messages
//! and parts only for the sessions the phone opened. Child sessions stay on
//! the desktop: the phone reads what they report through their parent.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::HashSet;
use std::hash::BuildHasher;

use systemprompt::engine::run::{EngineEvent, PermissionAsk, Reply, RunStatus};
use systemprompt::engine::store::{Change, SessionId};
use systemprompt::models::session::Session;
use systemprompt::models::session::run::QuestionAsk;

use super::wire::{DeskEvent, DeskOutcome, DeskPermission, DeskQuestion, DeskReply, DeskSettle};

fn session_event(session: &Session) -> Option<DeskEvent> {
    if session.is_child() {
        return None;
    }
    Some(if session.is_archived() {
        DeskEvent::SessionRemoved {
            session_id: session.id.clone(),
        }
    } else {
        DeskEvent::SessionUpdated {
            session: Box::new(session.clone()),
        }
    })
}

pub fn of_change<S: BuildHasher>(
    change: &Change,
    opened: &HashSet<SessionId, S>,
) -> Option<DeskEvent> {
    let open = |session: &SessionId| opened.contains(session);
    match change {
        Change::SessionCreated(session) | Change::SessionUpdated(session) => session_event(session),
        Change::SessionDeleted {
            id,
            parent_id: None,
            ..
        } => Some(DeskEvent::SessionRemoved {
            session_id: id.clone(),
        }),
        Change::MessageUpdated(message) if open(message.session_id()) => {
            Some(DeskEvent::MessageUpdated {
                message: message.clone(),
            })
        },
        Change::MessageRemoved {
            session_id,
            message_id,
        } if open(session_id) => Some(DeskEvent::MessageRemoved {
            session_id: session_id.clone(),
            message_id: message_id.clone(),
        }),
        Change::PartUpdated(part) if open(&part.session_id) => Some(DeskEvent::PartUpdated {
            part: Box::new(part.clone()),
        }),
        Change::PartDelta {
            session_id,
            message_id,
            part_id,
            delta,
            ..
        } if open(session_id) => Some(DeskEvent::PartDelta {
            session_id: session_id.clone(),
            message_id: message_id.clone(),
            part_id: part_id.clone(),
            delta: delta.clone(),
        }),
        _ => None,
    }
}

pub fn permission(ask: &PermissionAsk) -> DeskEvent {
    DeskEvent::PermissionAsked {
        permission: DeskPermission {
            id: ask.id.clone(),
            session_id: ask.session.clone(),
            call_id: Some(ask.call_id.clone()),
            action: ask.permission.clone(),
            resources: ask.patterns.clone(),
            message: (!ask.title.is_empty()).then(|| ask.title.clone()),
        },
    }
}

pub fn question(ask: &QuestionAsk) -> DeskEvent {
    DeskEvent::QuestionAsked {
        question: DeskQuestion {
            id: ask.id.clone(),
            session_id: ask.session.clone(),
            call_id: Some(ask.call_id.clone()),
        },
    }
}

pub const fn reply_of(reply: &Reply) -> DeskReply {
    match reply {
        Reply::Once => DeskReply::Once,
        Reply::Always => DeskReply::Always,
        Reply::Reject { .. } => DeskReply::Reject,
    }
}

pub fn status(session: &SessionId, status: &RunStatus) -> DeskEvent {
    DeskEvent::Status {
        session_id: session.clone(),
        running: !matches!(status, RunStatus::Idle),
        outcome: None,
    }
}

pub fn of_engine(event: &EngineEvent) -> Option<DeskEvent> {
    match event {
        EngineEvent::Status {
            session,
            status: run,
        } => Some(status(session, run)),
        EngineEvent::PermissionAsked(ask) => Some(permission(ask)),
        EngineEvent::PermissionResolved { id, reply, .. } => Some(DeskEvent::PermissionReplied {
            id: id.clone(),
            reply: reply_of(reply),
        }),
        EngineEvent::QuestionAsked(ask) => Some(question(ask)),
        EngineEvent::QuestionResolved { id, answered, .. } => Some(DeskEvent::QuestionSettled {
            id: id.clone(),
            state: if *answered {
                DeskSettle::Answered
            } else {
                DeskSettle::Cancelled
            },
        }),
        EngineEvent::SessionError { session, .. } => Some(DeskEvent::Status {
            session_id: session.clone(),
            running: false,
            outcome: Some(DeskOutcome::Failed),
        }),
        EngineEvent::McpChanged { .. } | EngineEvent::ModelsChanged => None,
    }
}
