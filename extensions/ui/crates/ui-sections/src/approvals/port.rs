//! The one port a host serves for Approvals: lend the section's state and
//! carry out a request. What it heard back comes in as an answer.

use super::problem::ApprovalsProblem;
use super::state::{ApprovalsState, Queue, Ticket};
use crate::row::RowRef;

/// What the person answered a held call with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Verdict {
    Once,
    // Why: for as long as the host's lasting grant holds (`Lasting`).
    Lasting,
    Deny,
}

/// What the section asks its host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalsRequest {
    Read,
    // Why: wakes the section when the queue changes.
    Watch,
    Detail(RowRef),
    Close,
    Decide {
        ticket: Ticket,
        call: RowRef,
        verdict: Verdict,
        // Why: what the person typed with a denial, unchanged.
        reason: Option<String>,
    },
}

/// The request a refusal answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalsAsked {
    Read,
    Detail(RowRef),
    Decide(Ticket),
}

/// What the host heard back.
#[derive(Debug, Clone)]
pub enum ApprovalsAnswer {
    Queue(Box<Queue>),
    // Why: the host took the answer; the next read of the queue records it.
    Decided(Ticket),
    Refused {
        asked: ApprovalsAsked,
        problem: ApprovalsProblem,
    },
}

/// What a host does for Approvals: lend the state and carry out a request.
///
/// A host may answer from inside `request` (what it already holds, or a
/// refusal), so the reducer never touches the state a request concerns after
/// asking it.
pub trait ApprovalsPort {
    fn approvals(&mut self) -> &mut ApprovalsState;
    fn request(&mut self, request: ApprovalsRequest);
}
