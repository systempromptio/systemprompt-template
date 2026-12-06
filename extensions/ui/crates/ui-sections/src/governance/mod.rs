//! Governance: the decisions the instance's governor took on the person's
//! tool calls and the rules in force, as every host holds them.
//!
//! [`GovernanceState`] is the section: what was last read, the search and
//! the filter that narrow the decisions, and the decision opened. A view
//! sends a [`GovernanceIntent`]; [`dispatch`] moves the state and hands the
//! host a [`GovernanceRequest`] through its [`GovernancePort`]; the host
//! carries it out its own way and gives back a [`GovernanceAnswer`], which
//! [`answer`] takes in. A request a host cannot serve is answered `Refused`
//! with [`GovernanceProblem::Withheld`], and the page says so.

pub mod intent;
pub mod model;
pub mod port;
pub mod problem;
pub mod reduce;
pub mod state;
pub mod words;

pub use intent::GovernanceIntent;
pub use model::{DecisionFilter, DecisionRow, GovernanceRead, Outcome, RuleLine, RuleSource};
pub use port::{GovernanceAnswer, GovernanceAsked, GovernancePort, GovernanceRequest};
pub use problem::{GovernanceCapability, GovernanceProblem};
pub use reduce::{answer, dispatch, enter};
pub use state::{GovernanceLoad, GovernanceState};
pub use words::GovernanceSay;
