//! The plaintext a paired phone and this desktop exchange inside the channel.
//!
//! A phone sends one [`PhoneOp`] as the body of a `POST /v1/remote` stream
//! and reads one [`DeskAnswer`] back; it follows the desktop on a
//! `GET /v1/events` stream of [`DeskEvent`] lines, one JSON object per line.
//! The field names and tags are the phone model's (`systemprompt-mobile`,
//! feature `remote`), which this crate cannot link.

use serde::{Deserialize, Serialize};
use systemprompt::engine::store::{CallId, MessageId, PartId, SessionId};
use systemprompt::identifiers::engine::{PermissionId, QuestionId};
use systemprompt::models::session::{Message, MessageError, MessageWithParts, Part, Session};

pub const ASK_PATH: &str = "/v1/remote";
pub const EVENTS_PATH: &str = "/v1/events";
pub const PAGE_PREFIX: &str = "/v1/sessions/";
pub const PAGE_SUFFIX: &str = "/messages";

/// A request a paired phone sends this desktop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum PhoneOp {
    Sync,
    Open {
        session_id: SessionId,
    },
    Prompt {
        session_id: SessionId,
        text: String,
    },
    Answer {
        question_id: QuestionId,
        answers: Vec<Vec<String>>,
    },
    Dismiss {
        question_id: QuestionId,
    },
    Decide {
        permission_id: PermissionId,
        reply: DeskReply,
    },
    Stop {
        session_id: SessionId,
    },
}

impl PhoneOp {
    pub const fn session_id(&self) -> Option<&SessionId> {
        match self {
            Self::Open { session_id }
            | Self::Prompt { session_id, .. }
            | Self::Stop { session_id } => Some(session_id),
            _ => None,
        }
    }
}

/// The desktop's answer to one [`PhoneOp`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum DeskAnswer {
    Done,
    Refused { reason: DeskRefusal },
}

/// Why the desktop refused a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeskRefusal {
    UnknownSession,
    UnknownRequest,
    AlreadySettled,
    Busy,
    NotAllowed,
}

/// How a permission request was answered; `Closed` when it went away
/// unanswered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeskReply {
    Once,
    Always,
    Reject,
    Closed,
}

/// How a turn ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeskOutcome {
    Succeeded,
    Failed,
    Interrupted,
}

/// What finished background work names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DeskReportSource {
    Subagent { session_id: SessionId },
    Shell { shell_id: String },
}

/// How finished background work said it ended, kept as sent when unknown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeskReportState {
    Completed,
    #[serde(untagged)]
    Other(String),
}

/// A permission request the engine put to the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// Why: lint-ok: core-duplicate desk remote wire permission; core's PairedPermission is app/mobile
pub struct DeskPermission {
    pub id: PermissionId,
    pub session_id: SessionId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call_id: Option<CallId>,
    pub action: String,
    #[serde(default)]
    pub resources: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// A question form the engine opened for a question tool call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// Why: lint-ok: core-duplicate the desk remote wire question; core's PairedAsk is app/mobile
pub struct DeskQuestion {
    pub id: QuestionId,
    pub session_id: SessionId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call_id: Option<CallId>,
}

/// How a question form was settled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeskSettle {
    Answered,
    Cancelled,
}

/// One change the desktop sends a following phone, in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DeskEvent {
    Reset,
    DesktopNamed {
        name: String,
    },
    SessionUpdated {
        session: Box<Session>,
    },
    SessionRemoved {
        session_id: SessionId,
    },
    MessageUpdated {
        message: Message,
    },
    MessageRemoved {
        session_id: SessionId,
        message_id: MessageId,
    },
    PartUpdated {
        part: Box<Part>,
    },
    PartDelta {
        session_id: SessionId,
        message_id: MessageId,
        part_id: PartId,
        delta: String,
    },
    Status {
        session_id: SessionId,
        running: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        outcome: Option<DeskOutcome>,
    },
    TurnEnded {
        session_id: SessionId,
        after: Option<MessageId>,
        at: i64,
        outcome: DeskOutcome,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<MessageError>,
    },
    Retrying {
        session_id: SessionId,
        message_id: MessageId,
        attempt: u32,
        at: i64,
        message: String,
    },
    Reported {
        session_id: SessionId,
        after: Option<MessageId>,
        at: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<DeskReportSource>,
        state: DeskReportState,
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
    PermissionAsked {
        permission: DeskPermission,
    },
    PermissionReplied {
        id: PermissionId,
        reply: DeskReply,
    },
    QuestionAsked {
        question: DeskQuestion,
    },
    QuestionSettled {
        id: QuestionId,
        state: DeskSettle,
    },
    SharingStopped {
        session_id: SessionId,
        reason: DeskShareEnd,
    },
}

/// Why the desktop stopped sharing a session with a phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeskShareEnd {
    StoppedOnDesktop,
}

/// One message of a transcript page with its parts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeskEntry {
    pub message: Message,
    pub parts: Vec<Part>,
}

impl From<MessageWithParts> for DeskEntry {
    fn from(entry: MessageWithParts) -> Self {
        Self {
            message: entry.message,
            parts: entry.parts,
        }
    }
}

/// One page of a session's transcript, oldest first, and whether older
/// messages remain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeskPage {
    pub session_id: SessionId,
    pub messages: Vec<DeskEntry>,
    pub more: bool,
}

impl DeskEvent {
    pub fn session_id(&self) -> Option<&SessionId> {
        match self {
            Self::SessionUpdated { session } => Some(&session.id),
            Self::MessageUpdated { message } => Some(message.session_id()),
            Self::PermissionAsked { permission } => Some(&permission.session_id),
            Self::QuestionAsked { question } => Some(&question.session_id),
            Self::PartUpdated { part } => Some(&part.session_id),
            Self::SessionRemoved { session_id }
            | Self::MessageRemoved { session_id, .. }
            | Self::PartDelta { session_id, .. }
            | Self::Status { session_id, .. }
            | Self::TurnEnded { session_id, .. }
            | Self::Retrying { session_id, .. }
            | Self::Reported { session_id, .. }
            | Self::SharingStopped { session_id, .. } => Some(session_id),
            _ => None,
        }
    }

    pub fn line(&self) -> Vec<u8> {
        // Why: discard-ok: a derived enum of derived records always serialises.
        let mut bytes = serde_json::to_vec(self).unwrap_or_default();
        bytes.push(b'\n');
        bytes
    }
}
