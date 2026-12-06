//! Scheduled: the routines an agent runs by itself, as every host holds them.
//!
//! [`ScheduledState`] is the section: the routines last read, the list's
//! filters, the page shown, the open form, the credentials pane and every
//! change drawn before the host has kept it. A view sends a
//! [`ScheduledIntent`]; [`dispatch`] moves the state and hands the host a
//! [`ScheduledRequest`] through its [`ScheduledPort`]; the host carries it
//! out its own way and gives back a [`ScheduledAnswer`], which [`answer`]
//! takes in. A request a host cannot serve is answered
//! `Refused` with [`ScheduledProblem::Withheld`], and the page says so.

pub mod credentials;
pub mod form;
pub mod intent;
pub mod list;
pub mod model;
pub mod port;
pub mod problem;
pub mod reduce;
pub mod state;
pub mod words;

pub use intent::ScheduledIntent;
pub use port::{ScheduledAnswer, ScheduledAsked, ScheduledPort, ScheduledRequest};
pub use problem::{
    InstanceFault, ScheduleFault, ScheduledCapability, ScheduledNotice, ScheduledNoticeTitle,
    ScheduledProblem,
};
pub use reduce::{answer, dispatch, enter, enter_at_list};
pub use state::{RoutineFacts, ScheduledPage, ScheduledPending, ScheduledState, Ticket};
pub use words::ScheduledSay;
