//! What the governance views read: the live line's facts, the rules that
//! apply to a session with their source, the decisions taken and a refusal
//! by policy. Core publishes the instance and its sync (`InstanceName`,
//! `SyncLine`) and the rule shape (`Rule`, `Action`); it has no screen
//! model yet for a session's applied rules or its decision log, so the host
//! reduces its audit rows to these.

use systemprompt_engine::config::{Action, Rule};
use systemprompt_harness::client::screen::governance::{Ago, InstanceName, SyncLine};

use super::PageLoad;
use crate::transcript::RowRef;

/// Where a rule, or the policy as a whole, comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PolicySource {
    Instance,
    Organisation,
    User,
    Project,
    Default,
}

/// The last decision the governor took, as the live line says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastDecision {
    pub action: Action,
    pub tool: String,
    pub ago: Ago,
}

/// The live line's facts: the instance, its sync, where the policy comes
/// from, the scope it governs (a role or a project, in words) and the last
/// decision it took, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveLine {
    pub instance: InstanceName,
    pub sync: SyncLine,
    pub policy: PolicySource,
    pub scope: String,
    pub last: Option<LastDecision>,
}

/// A rule in force for the session and the file or policy that sets it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedRule {
    pub id: RowRef,
    pub rule: Rule,
    pub source: PolicySource,
}

/// One decision the governor took for the session: the tool it was asked
/// about, what it decided, when, and the rule that decided it, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub id: RowRef,
    pub tool: String,
    pub subject: String,
    pub rule: Rule,
    pub source: PolicySource,
    pub ago: Ago,
}

/// A refusal by policy: the rule that refused, the scope it covers and
/// who can change it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyRefusal {
    pub rule: Rule,
    pub source: PolicySource,
    pub scope: String,
}

/// Whether the instance admits a destination (Drive, Brain, Governance).
/// One it does not admit stays in the sidebar, disabled, and its page says
/// why in one line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Admission {
    #[default]
    Admitted,
    Detached,
    NoExtension,
    NotGranted,
}

/// The inspector's governance detail for the open session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernanceDetail {
    pub admission: Admission,
    pub load: PageLoad,
    pub line: LiveLine,
    pub applied: Vec<AppliedRule>,
    pub decisions: Vec<Decision>,
}
