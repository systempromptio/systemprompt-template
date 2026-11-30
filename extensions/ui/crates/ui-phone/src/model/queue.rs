//! The approvals queue and the runs: rows, the opened card and the run's
//! log.

use chrono::{DateTime, Utc};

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
    pub id: String,
    pub tool: String,
    pub agent: String,
    pub summary: String,
    pub widening: Option<String>,
    pub requested_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub deciding: bool,
}

/// A call the instance recorded an outcome for, by this device or another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecidedRow {
    pub id: String,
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
    pub opened: Option<String>,
    /// The call whose last decision failed, and why, in a sentence.
    pub fault: Option<(String, String)>,
}

impl ApprovalsModel {
    #[must_use]
    pub fn pending_row(&self, id: &str) -> Option<&ApprovalRow> {
        self.pending.iter().find(|row| row.id == id)
    }

    #[must_use]
    pub fn decided_row(&self, id: &str) -> Option<&DecidedRow> {
        self.decided.iter().find(|row| row.id == id)
    }

    #[must_use]
    pub fn fault_for(&self, id: &str) -> Option<&str> {
        self.fault
            .as_ref()
            .filter(|(call, _)| call == id)
            .map(|(_, why)| why.as_str())
    }
}

/// One run as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRow {
    pub id: String,
    pub title: String,
    pub agent: String,
    pub state: String,
    pub tone: Tone,
    pub mode: String,
    pub pending: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// The runs list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunsModel {
    pub phase: ListPhase,
    pub rows: Vec<RunRow>,
    pub has_more: bool,
    /// Why a run cannot be started from the phone, when it cannot.
    pub start_blocked: Option<String>,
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
    pub id: String,
    pub phase: ListPhase,
    pub header: Option<RunRow>,
    pub events: Vec<EventLine>,
    pub outputs: Vec<EventLine>,
    pub connection: Connection,
    pub finished: bool,
    pub cancelling: bool,
    pub fault: Option<String>,
}
