//! What the governance views read: the live line's facts, the rules that
//! apply to a session with their source, the decisions taken and a refusal
//! by policy. Core publishes the instance and its sync (`InstanceName`,
//! `SyncLine`) and the rule shape (`Rule`, `Action`); it has no screen
//! model yet for a session's applied rules or its decision log, so the host
//! reduces its audit rows to these.

use systemprompt_screens::config::{Action, Rule};
use systemprompt_screens::destinations::DestinationAdmission;
use systemprompt_screens::governance::{Ago, InstanceName, SyncLine};
use systemprompt_ui_components::locale::Locale;

use super::PageLoad;
use crate::frame::work::Place;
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

/// The live line's facts.
///
/// The instance, its sync, where the policy comes from, the scope it governs
/// (a role or a project, in words) and the last decision it took, if any.
/// `locale` is the language the line, and the detail that carries it, speak.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveLine {
    pub instance: InstanceName,
    pub sync: SyncLine,
    pub policy: PolicySource,
    pub scope: String,
    pub last: Option<LastDecision>,
    pub locale: Locale,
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
pub struct GovernorDecision {
    pub id: RowRef,
    pub tool: String,
    pub subject: String,
    pub rule: Rule,
    pub source: PolicySource,
    pub ago: Ago,
    // Why: the conversation the call was made in, named over the first row
    // of its group so the same call in two sessions reads as two.
    pub group: Option<String>,
}

/// A refusal by policy: the rule that refused, the scope it covers and
/// who can change it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyRefusal {
    pub rule: Rule,
    pub source: PolicySource,
    pub scope: String,
}

/// Which decisions the centre's table lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DecisionFilter {
    #[default]
    All,
    Allowed,
    Denied,
    Session,
}

/// How the page is drawn where it has the width.
///
/// Where it stands, which decisions its table lists, whether a search
/// narrows them and which decision is open in the working pane, drawn on the
/// selection ground.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DecisionsWide {
    pub place: Place,
    pub filter: DecisionFilter,
    pub searching: bool,
    pub selected: Option<RowRef>,
}

/// The inspector's governance detail for the open session. `admission` is
/// the instance's statement for Governance; one it does not admit says why
/// in one line instead of the detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernanceDetail {
    pub admission: DestinationAdmission,
    pub load: PageLoad,
    pub line: LiveLine,
    pub applied: Vec<AppliedRule>,
    pub decisions: Vec<GovernorDecision>,
    // Why: Ask for access is drawn only where the host can send the ask.
    pub ask: bool,
    pub wide: DecisionsWide,
}
