//! Approvals: the calls held for the person's decision, as every host holds
//! them.
//!
//! [`ApprovalsState`] is the section: the queue last read, the request
//! opened, the second confirmation an allow that widens the sandbox asks,
//! the reason typed with a denial and every answer on its way to the host.
//! A view sends an [`ApprovalsIntent`]; [`dispatch`] moves the state and
//! hands the host an [`ApprovalsRequest`] through its [`ApprovalsPort`];
//! the host carries it out its own way and gives back an
//! [`ApprovalsAnswer`], which [`answer`] takes in. A request a host cannot
//! serve is answered `Refused` with [`ApprovalsProblem::Withheld`], and the
//! page says so.

pub mod intent;
pub mod model;
pub mod port;
pub mod problem;
pub mod reduce;
pub mod state;
pub mod words;

pub use intent::ApprovalsIntent;
pub use port::{ApprovalsAnswer, ApprovalsAsked, ApprovalsPort, ApprovalsRequest, Verdict};
pub use problem::{ApprovalsCapability, ApprovalsProblem};
pub use reduce::{answer, dispatch, enter};
pub use state::{ApprovalFeel, ApprovalsState, Deciding, Queue, QueueStanding, Ticket};
pub use words::ApprovalsSay;
