//! Conversation as one window or one phone holds it.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::model::{AgentChoice, Attachment, Mention, SessionRow};
use super::problem::{Capability, ConversationProblem, Serves};
use super::sessions::SessionList;
use super::transcript::Transcript;
use crate::row::RowRef;

/// One change on its way to the host, so its refusal finds what it changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ticket(u64);

/// The feel of a moment, for a host that has haptics to play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feel {
    Commit,
    Stop,
    // Why: a menu or a sheet opened under a held finger.
    Snap,
    Refused,
}

/// Whether the transcript keeps its newest line in view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Follow {
    #[default]
    Latest,
    // Why: the reader scrolled up; `unseen` once a line arrived since.
    Reading {
        unseen: bool,
    },
}

/// The sheet the composer has open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComposerSheet {
    Agents,
    Mentions,
}

/// What the page says once, off to the side of what it was about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PassingWord {
    Copied,
    Refused(ConversationProblem),
}

/// The Conversation section.
#[derive(Debug, Clone, Default)]
pub struct ConversationState {
    pub locale: Locale,
    pub serves: Serves,
    pub sessions: SessionList,
    pub search: TextEdit,
    // Why: the session whose menu is open.
    pub menu: Option<RowRef>,
    // Why: the session whose title is being edited, and the title as typed.
    pub renaming: Option<RowRef>,
    pub rename: TextEdit,
    // Why: the session whose deletion waits to be confirmed.
    pub deleting: Option<RowRef>,
    pub agents: Vec<AgentChoice>,
    // Why: the agent a new conversation starts with; the first listed
    // until one is picked.
    pub agent: Option<String>,
    // Why: what an empty conversation offers to start from.
    pub suggestions: Vec<String>,
    pub open: Option<Transcript>,
    pub draft: TextEdit,
    pub sheet: Option<ComposerSheet>,
    pub mention_query: TextEdit,
    pub mentions: Vec<Mention>,
    pub attachments: Vec<Attachment>,
    // Why: the lines whose tool calls are disclosed.
    pub tools_open: Vec<usize>,
    pub follow: Follow,
    // Why: the line whose menu is open, and the one shown for selecting.
    pub message_menu: Option<usize>,
    pub selecting: Option<usize>,
    pub notice: Option<PassingWord>,
    pub feels: Vec<Feel>,
    pub watching: bool,
    pub tickets: u64,
}

impl ConversationState {
    pub const fn ticket(&mut self) -> Ticket {
        self.tickets += 1;
        Ticket(self.tickets)
    }

    pub fn take_feels(&mut self) -> Vec<Feel> {
        std::mem::take(&mut self.feels)
    }

    pub const fn take_notice(&mut self) -> Option<PassingWord> {
        self.notice.take()
    }

    #[must_use]
    pub fn can(&self, capability: Capability) -> bool {
        self.serves.has(capability)
    }

    // Why: the agent a send from an empty composer starts with.
    #[must_use]
    pub fn starting_agent(&self) -> Option<&AgentChoice> {
        let picked = self
            .agent
            .as_ref()
            .and_then(|name| self.agents.iter().find(|a| &a.name == name));
        picked.or_else(|| self.agents.first())
    }

    #[must_use]
    pub fn menu_row(&self) -> Option<&SessionRow> {
        self.sessions.row(self.menu.as_ref()?)
    }

    #[must_use]
    pub fn is_open(&self, row: &RowRef) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| open.conversation.as_ref() == Some(row))
    }

    // Why: the words of one line of the open transcript, for Copy and
    // Select text.
    #[must_use]
    pub fn line_text(&self, line: usize) -> Option<&str> {
        self.open.as_ref()?.lines.get(line)?.text()
    }
}
