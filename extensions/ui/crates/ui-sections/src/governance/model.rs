//! What the Governance views read: a rule in force with where it is set, a
//! decision the governor took and one read of both. The host maps what it
//! holds onto these; nothing here reads core.

use chrono::{DateTime, Utc};

use crate::row::RowRef;

/// What the governor decided for one call, or what a rule does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome {
    Allowed,
    // Why: allowed, with a finding recorded against it.
    Warned,
    Asked,
    Denied,
    // Why: the call waits on a person's answer.
    Pending,
}

impl Outcome {
    // Why: the call went ahead.
    #[must_use]
    pub const fn went_ahead(self) -> bool {
        matches!(self, Self::Allowed | Self::Warned)
    }
}

/// Where a rule, or the policy as a whole, comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleSource {
    Instance,
    Organisation,
    User,
    Project,
    Default,
}

/// A rule in force: what it does to which calls, and where it is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleLine {
    pub id: RowRef,
    pub outcome: Outcome,
    pub permission: String,
    pub pattern: String,
    pub source: RuleSource,
}

/// One decision: the tool the call named, what it acted on (a command, a
/// path; empty when the call names none), the outcome and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionRow {
    pub id: RowRef,
    pub tool: String,
    pub subject: String,
    pub outcome: Outcome,
    pub source: RuleSource,
    // Why: the policy and the reason as the instance recorded them, where
    // the host's read carries them.
    pub policy: Option<String>,
    pub reason: Option<String>,
    pub at: DateTime<Utc>,
    // Why: the session the call was made in, by the host's own key.
    pub session: Option<RowRef>,
    pub trace: Option<String>,
}

/// Which decisions are listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DecisionFilter {
    #[default]
    All,
    Allowed,
    Denied,
    // Why: those of the session the host has open.
    Session,
}

/// One read: the rules in the order they apply, the decisions in the order
/// the host lists them, whether older ones remain and when it answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernanceRead {
    pub rules: Vec<RuleLine>,
    pub decisions: Vec<DecisionRow>,
    pub more: bool,
    pub at: DateTime<Utc>,
}
