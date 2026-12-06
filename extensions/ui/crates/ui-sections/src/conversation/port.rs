//! The one port a host serves for Conversation: lend the section's state and
//! carry out a request. What it heard back comes in as an answer.

use super::model::{AgentChoice, Attachment, Mention};
use super::problem::{ConversationCapability, ConversationProblem};
use super::sessions::SessionsHeard;
use super::state::{ConversationState, Ticket};
use super::transcript::Transcript;
use crate::row::RowRef;

/// A change to one session of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionChange {
    Rename(String),
    Archive,
    Restore,
    Delete,
}

impl SessionChange {
    #[must_use]
    pub const fn capability(&self) -> ConversationCapability {
        match self {
            Self::Rename(_) => ConversationCapability::Rename,
            Self::Archive | Self::Restore => ConversationCapability::Archive,
            Self::Delete => ConversationCapability::Delete,
        }
    }
}

/// Something asked of one message that only some hosts serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MessageAct {
    Retry,
    EditResend,
    Revert,
}

impl MessageAct {
    #[must_use]
    pub const fn capability(self) -> ConversationCapability {
        match self {
            Self::Retry => ConversationCapability::Retry,
            Self::EditResend => ConversationCapability::EditResend,
            Self::Revert => ConversationCapability::Revert,
        }
    }
}

/// What the section asks its host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConversationRequest {
    ReadSessions,
    // Why: wakes the section when the list or the open transcript changes.
    Watch,
    MoreSessions,
    ShowArchived(bool),
    Change {
        ticket: Ticket,
        row: RowRef,
        change: SessionChange,
    },
    // Why: a run's row opens the host's own page for it.
    Open(RowRef),
    Start {
        agent: String,
    },
    // Why: nothing is open any more; the host shows where a new one starts.
    Leave,
    Send {
        text: String,
    },
    Stop,
    RetrySend,
    OpenArtifact(RowRef),
    SearchMentions {
        query: String,
    },
    Attach,
    Detach(usize),
    // Why: the device's clipboard.
    Copy {
        text: String,
    },
    Message {
        act: MessageAct,
        line: usize,
    },
}

/// The request a refusal answers.
#[expect(
    variant_size_differences,
    reason = "a refusal is rare and short-lived; boxing a ticket would cost more than it saves"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationAsked {
    Sessions,
    Change(Ticket),
    Open,
    Send,
    Stop,
    Mentions,
    Attach,
    Artifact,
    Message(MessageAct),
}

/// What the host heard back.
#[derive(Debug, Clone)]
pub enum ConversationAnswer {
    Sessions(Box<SessionsHeard>),
    Agents(Vec<AgentChoice>),
    Transcript(Box<Transcript>),
    // Why: the host took the change; the next read of the list records it.
    Changed(Ticket),
    Mentions(Vec<Mention>),
    Attachments(Vec<Attachment>),
    Refused {
        asked: ConversationAsked,
        problem: ConversationProblem,
    },
}

/// What a host does for Conversation: lend the state and carry out a
/// request.
///
/// A host may answer from inside `request` (what it already holds, or a
/// refusal), so the reducer never touches the state a request concerns after
/// asking it.
pub trait ConversationPort {
    fn conversation(&mut self) -> &mut ConversationState;
    fn request(&mut self, request: ConversationRequest);
}
