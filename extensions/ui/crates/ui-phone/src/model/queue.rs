//! The approvals queue and the runs: rows, the opened card and the run's
//! log.

use chrono::{DateTime, Utc};
use systemprompt_identifiers::{CallId, ContextId};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::{Connection, ListPhase};

/// How a state reads at a glance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Neutral,
    Active,
    Waiting,
    Good,
    Bad,
}

/// One held call waiting for a decision. `summary` is the instance's
/// redaction of its input; `widening` names what an allow would grant
/// beyond the sandbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRow {
    pub id: CallId,
    pub tool: String,
    pub agent: String,
    pub summary: String,
    pub widening: Option<String>,
    pub rule: Option<String>,
    pub requested_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub deciding: bool,
}

/// A call the instance recorded an outcome for, by this device or another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecidedRow {
    pub id: CallId,
    pub tool: String,
    pub outcome: String,
    pub tone: Tone,
    pub by: Option<String>,
    pub at: DateTime<Utc>,
    pub elsewhere: bool,
}

/// The approval queue.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ApprovalsModel {
    pub phase: ListPhase,
    pub pending: Vec<ApprovalRow>,
    pub decided: Vec<DecidedRow>,
    pub opened: Option<CallId>,
    // Why: the call whose last decision failed, and why, in a sentence.
    pub fault: Option<(CallId, String)>,
}

impl ApprovalsModel {
    #[must_use]
    pub fn pending_row(&self, id: &CallId) -> Option<&ApprovalRow> {
        self.pending.iter().find(|row| row.id == *id)
    }

    #[must_use]
    pub fn decided_row(&self, id: &CallId) -> Option<&DecidedRow> {
        self.decided.iter().find(|row| row.id == *id)
    }

    #[must_use]
    pub fn fault_for(&self, id: &CallId) -> Option<&str> {
        self.fault
            .as_ref()
            .filter(|(call, _)| call == id)
            .map(|(_, why)| why.as_str())
    }
}

/// One run as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRow {
    pub id: ContextId,
    pub title: String,
    pub agent: String,
    pub state: String,
    pub tone: Tone,
    pub mode: String,
    pub pending: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Which runs the list shows: one compact choice, not a chip per state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RunScope {
    #[default]
    All,
    Active,
    Finished,
}

impl RunScope {
    pub const ALL: [Self; 3] = [Self::All, Self::Active, Self::Finished];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Active => "Active",
            Self::Finished => "Finished",
        }
    }
}

/// What the last start came to: the run it opened, or why it was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartOutcome {
    Started { run: ContextId },
    Refused { why: String },
}

/// The runs list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunsModel {
    pub phase: ListPhase,
    pub rows: Vec<RunRow>,
    pub has_more: bool,
    // Why: a run that cannot be started from the phone names the reason.
    pub start_blocked: Option<String>,
    pub scope: RunScope,
    pub starting: bool,
    pub started: Option<StartOutcome>,
}

/// The start form, as typed, kept while its page is backed out of.
///
/// `asked` holds from the press until the instance answers; `address_fault` is
/// a repository address the phone refused to send because it carries a
/// credential.
#[derive(Clone)]
pub struct StartDraft {
    pub agent: Option<String>,
    pub prompt: TextEdit,
    pub repository: TextEdit,
    pub git_ref: TextEdit,
    pub asked: bool,
    pub address_fault: bool,
}

impl Default for StartDraft {
    fn default() -> Self {
        Self {
            agent: None,
            prompt: TextEdit::new(""),
            repository: TextEdit::new(""),
            git_ref: TextEdit::new(""),
            asked: false,
            address_fault: false,
        }
    }
}

impl std::fmt::Debug for StartDraft {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StartDraft")
            .field("agent", &self.agent)
            .field("prompt", &self.prompt.text)
            .field("asked", &self.asked)
            .field("address_fault", &self.address_fault)
            .finish_non_exhaustive()
    }
}

/// One served event of a run's log, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventLine {
    pub seq: u64,
    pub kind: String,
    pub text: String,
    pub at: DateTime<Utc>,
}

/// One run: its header, its log in order, its outputs and its controls.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunDetailModel {
    pub id: Option<ContextId>,
    pub phase: ListPhase,
    pub header: Option<RunRow>,
    pub events: Vec<EventLine>,
    pub outputs: Vec<EventLine>,
    pub connection: Connection,
    pub finished: bool,
    pub cancelling: bool,
    pub fault: Option<String>,
}
