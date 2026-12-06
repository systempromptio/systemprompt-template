//! Notifications: the inbox of what happened while the person was away, as
//! every host holds it.
//!
//! [`NotificationsState`] is the section: the feed last read, the marks drawn
//! before the instance has kept them, the notice opened and where this
//! device's push notifications stand. A view sends a [`NotificationIntent`];
//! [`dispatch`] moves the state and hands the host a
//! [`NotificationsRequest`] through its [`NotificationsPort`]; the host
//! carries it out its own way and gives back a [`NotificationsAnswer`], which
//! [`answer`] takes in. A request a host cannot serve is answered `Refused`
//! with [`NoticesProblem::Withheld`], and the page says so.

pub mod group;
pub mod intent;
pub mod model;
pub mod port;
pub mod problem;
pub mod reduce;
pub mod state;
pub mod words;

pub use group::{
    Actor, ArrivalSummary, InboxEntry, InboxFilter, NoticeGroup, NoticeKind, NoticeSource,
    Provenance, group, sources_present, summarise_arrivals, visible,
};
pub use intent::NotificationIntent;
pub use port::{
    MarkScope, NotificationsAnswer, NotificationsAsked, NotificationsPort, NotificationsRequest,
    PushAsk,
};
pub use problem::{NoticesProblem, NotificationsCapability};
pub use reduce::{answer, dispatch, enter};
pub use state::{
    Feed, FeedStanding, NotificationsOpened, NotificationsState, PushStanding, Retry, Stay,
};
pub use words::NoticesSay;
