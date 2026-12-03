//! Chat, home, sign-in and the drawer's session list.

use chrono::{DateTime, Utc};
use systemprompt_identifiers::{CallId, ContextId};

use super::{Connection, ListPhase, Tone};
use crate::route::Destination;

/// One item of a conversation in the order it happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatLine {
    // Why: `at` is absent for a line the session's own record holds that
    // this device did not send.
    Me {
        text: String,
        at: Option<DateTime<Utc>>,
    },
    Agent {
        text: String,
        complete: bool,
    },
    Tool {
        name: String,
        finished: bool,
    },
}

/// A call the conversation holds for a decision, drawn inline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldCard {
    pub id: CallId,
    pub tool: String,
    pub summary: String,
    pub expires_at: DateTime<Utc>,
}

/// One conversation with an agent.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChatModel {
    pub agent: String,
    pub agents: Vec<String>,
    pub open: bool,
    pub phase: ListPhase,
    pub lines: Vec<ChatLine>,
    pub held: Vec<HeldCard>,
    pub streaming: bool,
    pub sending: bool,
    pub stopping: bool,
    pub sent: usize,
    pub connection: Connection,
    pub fault: Option<String>,
    // Why: set once the session's log says it stopped without finishing.
    pub ended: Option<String>,
    pub tools_open: Vec<usize>,
    // Why: how many lines the conversation held at its last snapshot; a line
    // past them arrived since and enters once.
    pub settled: usize,
    pub session: Option<ContextId>,
    // Why: the conversation this model draws, once the instance has named it
    // (a new one is unnamed until its first send).
    pub context: Option<ContextId>,
}

/// A session in the drawer's list: a run or a past conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRow {
    pub id: ContextId,
    pub title: String,
    pub mode: String,
    pub tone: Tone,
    pub run: bool,
    pub updated_at: DateTime<Utc>,
    pub agent: String,
}

impl SessionRow {
    // Why: the row's heading and, under it, the agent; a title that is empty
    // or is the agent's name shows the agent once.
    #[must_use]
    pub fn heading(&self) -> (&str, Option<&str>) {
        let title = self.title.trim();
        if title.is_empty() || title == self.agent {
            (self.agent.as_str(), None)
        } else if self.agent.is_empty() {
            (title, None)
        } else {
            (title, Some(self.agent.as_str()))
        }
    }
}

/// A chip on home, built from an admitted feature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub destination: Destination,
    pub label: String,
    pub count: u32,
}

/// Home: the empty conversation with suggestions.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HomeModel {
    pub greeting: String,
    pub suggestions: Vec<Suggestion>,
    pub phase: ListPhase,
}

/// The step of the one sign-in card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInStage {
    // Why: a live phone's first frames, before the client says whether it
    // holds a session: the launch page, never a form.
    Launching,
    Address {
        checking: bool,
        problem: Option<String>,
    },
    Managed {
        address: String,
        checking: bool,
        problem: Option<String>,
    },
    Options {
        instance: String,
        browser: bool,
        pairing: bool,
    },
    Browser {
        instance: String,
    },
    Restoring {
        instance: String,
    },
    Pairing {
        checking: bool,
        problem: Option<String>,
    },
    Update {
        floor: String,
        running: String,
        update: Option<String>,
    },
    Trust {
        offered: String,
        pinned: Option<String>,
    },
    Problem(SignInProblem),
    Syncing,
    SyncFailed {
        cause: String,
    },
    Unavailable {
        cause: String,
    },
    Lapsed {
        instance: String,
        address: String,
    },
}

/// A refusal that is its own step: nothing on the address field fixes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInProblem {
    CleartextRefused { address: String },
    CertificateRefused { address: String },
    Incompatible { missing: Vec<String> },
    Denied { instance: String },
}

impl Default for SignInStage {
    fn default() -> Self {
        Self::Address {
            checking: false,
            problem: None,
        }
    }
}

impl SignInStage {
    #[must_use]
    pub const fn id(&self) -> &'static str {
        match self {
            Self::Launching => "launching",
            Self::Address { .. } => "address",
            Self::Managed { .. } => "managed",
            Self::Options { .. } => "options",
            Self::Browser { .. } => "browser",
            Self::Restoring { .. } => "restoring",
            Self::Pairing { .. } => "pairing",
            Self::Update { .. } => "update",
            Self::Trust { .. } => "trust",
            Self::Problem(_) => "problem",
            Self::Syncing => "syncing",
            Self::SyncFailed { .. } => "sync-failed",
            Self::Unavailable { .. } => "unavailable",
            Self::Lapsed { .. } => "lapsed",
        }
    }
}

/// Where the pairing step's camera stands: not in use, its reason shown
/// before the system asks, scanning, or refused by the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Camera {
    #[default]
    Off,
    Rationale,
    Scanning,
    Denied,
}

/// The past conversations' filter and paging.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HistoryModel {
    pub phase: ListPhase,
    pub agent: Option<String>,
    pub more: bool,
}
