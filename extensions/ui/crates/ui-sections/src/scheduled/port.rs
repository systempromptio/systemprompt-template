//! The one port a host serves for Scheduled: lend the section's state and
//! carry out a request. What it heard back comes in as an answer.

use super::credentials::{CredentialKind, HeldCredential, SecretValue};
use super::form::{RoutineDraft, RoutineForm};
use super::model::RoutineRow;
use super::problem::ScheduledProblem;
use super::state::{RoutineFacts, ScheduledState, Ticket};
use crate::row::RowRef;

/// What the section asks its host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduledRequest {
    Read,
    // Why: wakes the section on a change or the next minute.
    Watch,
    Sync,
    Detail(RowRef),
    // Why: the form opened on a new routine, or on the one named.
    Compose(Option<RowRef>),
    SetEnabled {
        ticket: Ticket,
        id: RowRef,
        on: bool,
    },
    Delete {
        ticket: Ticket,
        id: RowRef,
    },
    Duplicate {
        ticket: Ticket,
        id: RowRef,
        name: String,
    },
    MoveHere {
        ticket: Ticket,
        id: RowRef,
    },
    Save {
        ticket: Ticket,
        editing: Option<RowRef>,
        draft: Box<RoutineDraft>,
    },
    RunNow(RowRef),
    ShowRuns(RowRef),
    OpenRun(RowRef),
    Credentials,
    SaveCredential {
        kind: CredentialKind,
        name: String,
        secret: SecretValue,
        replace: bool,
    },
    Revoke(RowRef),
    Grant {
        ticket: Ticket,
        credential: RowRef,
        routine: RowRef,
    },
}

/// The request a refusal answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduledAsked {
    Read,
    Sync,
    Detail,
    Compose,
    Edit(Ticket),
    Run(RowRef),
    Runs,
    Credentials,
    SaveCredential,
    Revoke,
    Grant,
}

/// What the host heard back.
#[derive(Debug, Clone)]
pub enum ScheduledAnswer {
    Rows(Vec<RoutineRow>),
    // Why: the watch woke; `shown` says whether Scheduled is on screen.
    Ticked {
        shown: bool,
    },
    Synced {
        offline: bool,
    },
    Detail(Box<RoutineFacts>),
    Compose {
        editing: Option<RowRef>,
        form: Box<RoutineForm>,
    },
    Kept(Ticket),
    Saved {
        ticket: Ticket,
        id: RowRef,
    },
    Launched(RowRef),
    Credentials(Vec<HeldCredential>),
    CredentialSaved,
    Revoked,
    Refused {
        asked: ScheduledAsked,
        problem: ScheduledProblem,
    },
}

/// What a host does for Scheduled: lend the state and carry out a request.
///
/// A host may answer from inside `request` (what it already holds, or a
/// refusal), so the reducer never touches the state a request concerns after
/// asking it.
pub trait ScheduledPort {
    fn scheduled(&mut self) -> &mut ScheduledState;
    fn request(&mut self, request: ScheduledRequest);
}
