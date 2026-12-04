//! The open conversation: who it is with, its lines, the calls it holds and
//! whether a reply is on its way.

use super::model::Line;
use super::naming;
use super::problem::ConversationProblem;
use crate::approvals::model::WaitingApproval;
use crate::row::RowRef;

/// Where the transcript's read stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum TranscriptLoad {
    #[default]
    Loading,
    Ready,
    Failed {
        cause: String,
    },
}

/// What the conversation is doing now, which decides the send control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Turn {
    #[default]
    Idle,
    Sending,
    Streaming,
    Stopping,
}

/// One conversation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Transcript {
    // Why: absent for a conversation the host has not named yet (a new one
    // is unnamed until its first send is taken).
    pub conversation: Option<RowRef>,
    pub agent: String,
    pub title: String,
    pub load: TranscriptLoad,
    pub lines: Vec<Line>,
    pub held: Vec<WaitingApproval>,
    pub turn: Turn,
    // Why: how many messages the host has taken from this device.
    pub sent: usize,
    pub send_failed: Option<ConversationProblem>,
    // Why: said once the session stopped without finishing.
    pub ended: Option<String>,
    // Why: how many lines were on screen at the last read; a line past
    // them arrived since and enters once.
    pub settled: usize,
}

impl Transcript {
    #[must_use]
    pub fn with(agent: impl Into<String>, conversation: Option<RowRef>) -> Self {
        Self {
            conversation,
            agent: agent.into(),
            ..Self::default()
        }
    }

    // Why: the bar's words for this conversation: its title, else its agent.
    #[must_use]
    pub fn heading(&self) -> String {
        naming::heading(&self.title, &self.agent).title
    }

    // Why: the first thing the person asked here, which titles a
    // conversation the instance has not.
    #[must_use]
    pub fn first_prompt(&self) -> Option<&str> {
        self.lines.iter().find_map(|line| match line {
            Line::Mine { text, .. } => Some(text.as_str()),
            _ => None,
        })
    }

    #[must_use]
    pub const fn busy(&self) -> bool {
        !matches!(self.turn, Turn::Idle)
    }

    // Why: whether `next` is this conversation as the host read it again:
    // the same name, or this one named for the first time.
    #[must_use]
    pub fn continues_into(&self, next: &Self) -> bool {
        match (&self.conversation, &next.conversation) {
            (Some(shown), Some(next)) => shown == next,
            (None, _) => true,
            (Some(_), None) => false,
        }
    }
}
