//! The one port a host serves for Governance: lend the section's state and
//! carry out a request. What it heard back comes in as an answer.

use super::model::GovernanceRead;
use super::problem::GovernanceProblem;
use super::state::GovernanceState;
use crate::row::RowRef;

/// What the section asks its host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GovernanceRequest {
    Read,
    Older,
    // Why: the decision shown where this host shows one (a pane, a pushed
    // page), and put away again.
    Open(RowRef),
    Close,
    // Why: where the rules are written, at the rule named or at their list.
    Rules(Option<RowRef>),
    AskAccess(RowRef),
}

/// The request a refusal answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GovernanceAsked {
    Read,
    Older,
    Rules,
    Access,
}

/// What the host heard back.
#[derive(Debug, Clone)]
pub enum GovernanceAnswer {
    Read(Box<GovernanceRead>),
    // Why: the host now reads for another scope (another session), so what
    // was read belongs to a page that is gone.
    Rescoped,
    Refused {
        asked: GovernanceAsked,
        problem: GovernanceProblem,
    },
}

/// What a host does for Governance: lend the state and carry out a request.
///
/// A host may answer from inside `request` (what it already holds, or a
/// refusal), so the reducer never touches the state a request concerns after
/// asking it.
pub trait GovernancePort {
    fn governance(&mut self) -> &mut GovernanceState;
    fn request(&mut self, request: GovernanceRequest);
}
