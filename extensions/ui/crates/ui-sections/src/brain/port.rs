//! The one port a host serves for the Brain: lend the section's state and
//! carry out a request. What it heard back comes in as an answer.

use super::draft::EnterDraft;
use super::model::{
    FactAct, FactFilter, FactRow, FactsRead, FieldLine, ProposalRow, TimelineLine, Verdict,
};
use super::problem::BrainProblem;
use super::state::BrainState;
use crate::row::RowRef;

/// What the section asks its host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainRequest {
    // Why: the facts under the filter in force, and the proposals.
    Read,
    // Why: the filter changed; the facts are read again under it.
    Narrow(FactFilter),
    More,
    // Why: the fact shown where this host shows one (a pane, a pushed
    // page) and read with its timeline, and put away again.
    Open(RowRef),
    Close,
    Act {
        fact: RowRef,
        act: FactAct,
        reason: String,
    },
    Enter(EnterDraft),
    Edit {
        fact: RowRef,
        fields: Vec<FieldLine>,
    },
    Erase(RowRef),
    Decide {
        proposal: RowRef,
        verdict: Verdict,
    },
}

/// The request a refusal answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Asked {
    Read,
    More,
    Proposals,
    Fact,
    Act(FactAct),
    Enter,
    Edit,
    Erase,
    Decide,
}

/// A change the host carried out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Done {
    Acted(FactAct),
    // Why: taken in by the instance; the fact appears once it is processed.
    Entered,
    Edited,
    Erased(RowRef),
    Decided(Verdict),
}

/// The open fact as the host read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactRead {
    pub row: FactRow,
    pub timeline: Vec<TimelineLine>,
}

/// What the host heard back.
#[derive(Debug, Clone)]
pub enum BrainAnswer {
    Facts(Box<FactsRead>),
    Proposals(Vec<ProposalRow>),
    Fact(Box<FactRead>),
    Done(Done),
    Refused { asked: Asked, problem: BrainProblem },
}

/// What a host does for the Brain: lend the state and carry out a request.
///
/// A host may answer from inside `request` (what it already holds, or a
/// refusal), so the reducer never touches the state a request concerns after
/// asking it.
pub trait BrainPort {
    fn brain(&mut self) -> &mut BrainState;
    fn request(&mut self, request: BrainRequest);
}
