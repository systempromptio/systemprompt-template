//! What the Brain views read: a fact with what may be done to it, a line of
//! its timeline, a proposal and one read of the facts. The host maps what it
//! holds onto these; nothing here reads core.

use chrono::{DateTime, Utc};

use crate::row::RowRef;

/// Where a fact stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FactStatus {
    Candidate,
    Proposed,
    Confirmed,
    Disputed,
    Stale,
    Superseded,
    Retired,
}

impl FactStatus {
    pub const ALL: [Self; 7] = [
        Self::Candidate,
        Self::Proposed,
        Self::Confirmed,
        Self::Disputed,
        Self::Stale,
        Self::Superseded,
        Self::Retired,
    ];

    // Why: a fact still in use, as opposed to one replaced or withdrawn.
    #[must_use]
    pub const fn is_live(self) -> bool {
        !matches!(self, Self::Superseded | Self::Retired)
    }
}

/// What a person does to the open fact. The host says which of them a fact
/// offers ([`FactRow::acts`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FactAct {
    Confirm,
    Dispute,
    Retract,
    Pin,
    Unpin,
}

impl FactAct {
    // Why: a dispute and a retraction are sent with why.
    #[must_use]
    pub const fn takes_reason(self) -> bool {
        matches!(self, Self::Dispute | Self::Retract)
    }

    // Why: a dispute with no reason is refused before it is sent.
    #[must_use]
    pub const fn needs_reason(self) -> bool {
        matches!(self, Self::Dispute)
    }
}

/// One field of a fact as text: its name and its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldLine {
    pub name: String,
    pub value: String,
}

/// Where a fact came from.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Origin {
    // Why: a person entered it.
    Entered,
    Document,
    Comment,
    Session,
    Run,
    // Why: drawn from many sessions over a window.
    Aggregate,
    // Why: another system, by the name the instance gives it.
    External(String),
}

/// One fact: what it states about which subject, where it stands and what
/// the host lets a person do to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactRow {
    pub id: RowRef,
    pub statement: String,
    pub kind: String,
    pub subject: String,
    pub origin: Origin,
    pub status: FactStatus,
    pub pinned: bool,
    pub observed: DateTime<Utc>,
    pub updated: DateTime<Utc>,
    pub fields: Vec<FieldLine>,
    pub acts: Vec<FactAct>,
}

/// What changed a fact at one revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FactChange {
    Created,
    Revised,
    Merged,
    FieldsEdited,
    Confirmed,
    Disputed,
    DisputeResolved,
    Staled,
    Superseded,
    Retracted,
    Pinned,
    Unpinned,
    ReviewDue,
    Expired,
    Rescoped,
}

/// An audience a fact moved from or to, keyed as the instance gave it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Audience {
    Person(String),
    Project(String),
    Group(String),
    Org,
}

/// Where a rescoped fact moved; a side is `None` when the reader is not in
/// that audience, so only that it moved is shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScopeMoveLine {
    pub from: Option<Audience>,
    pub to: Option<Audience>,
}

/// One revision of the open fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineLine {
    pub revision: u32,
    pub change: FactChange,
    pub actor: Option<String>,
    pub status: FactStatus,
    pub moved: Option<ScopeMoveLine>,
    pub at: DateTime<Utc>,
}

/// What a proposal would change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProposalKind {
    Settings,
    Facts,
}

/// Where a proposal stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProposalState {
    Open,
    Approved,
    Rejected,
}

/// A person's answer to a proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ruling {
    Approve,
    Reject,
}

/// A change to the brain an analysis proposes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalRow {
    pub id: RowRef,
    pub summary: String,
    pub analysis: String,
    pub kind: ProposalKind,
    pub state: ProposalState,
    pub at: DateTime<Utc>,
}

/// Which facts the host is asked for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FactFilter {
    // Why: in the order of [`FactStatus::ALL`]; none means every status.
    pub statuses: Vec<FactStatus>,
    pub kind: Option<String>,
    pub subject: Option<String>,
}

impl FactFilter {
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.statuses.is_empty() && self.kind.is_none() && self.subject.is_none()
    }

    #[must_use]
    pub fn has(&self, status: FactStatus) -> bool {
        self.statuses.contains(&status)
    }

    pub fn toggle(&mut self, status: FactStatus) {
        let chosen = !self.has(status);
        self.statuses = FactStatus::ALL
            .into_iter()
            .filter(|known| {
                if *known == status {
                    chosen
                } else {
                    self.has(*known)
                }
            })
            .collect();
    }
}

/// One read of the facts: the rows in the host's order, whether more remain
/// and when it answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactsRead {
    pub rows: Vec<FactRow>,
    pub more: bool,
    pub at: DateTime<Utc>,
}

/// The two lists of the Brain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BrainTab {
    #[default]
    Facts,
    // Why: the proposals awaiting a decision, and those decided.
    Review,
}
