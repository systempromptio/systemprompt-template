//! The one port a host serves for Notifications: lend the section's state
//! and carry out a request. What it heard back comes in as an answer.

use systemprompt_ui_components::reference::Reference;

use super::problem::NoticesProblem;
use super::state::{Feed, NotificationsState, PushStanding, Stay};
use crate::row::RowRef;

/// Which notices a mark is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkScope {
    One(RowRef),
    All,
}

/// What a press on the push line asks of the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PushAsk {
    // Why: the system's own permission prompt.
    Allow,
    Settings,
    Register,
    Revoke,
}

/// What the section asks its host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotificationsRequest {
    Read,
    // Why: wakes the section when the feed changes.
    Watch,
    Older,
    Mark(MarkScope),
    // Why: the notice's subject opened where this host keeps it; a host
    // with no page for it answers that the notice stays.
    Open(RowRef),
    Close,
    // Why: what a notice names, opened in the host's own pages; a host
    // with none leaves it.
    Reference(Reference),
    AskAccess,
    Push(PushAsk),
}

/// The request a refusal answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotificationsAsked {
    Read,
    Older,
    Mark(MarkScope),
    Open(RowRef),
    Access,
    Push(PushAsk),
}

/// What the host heard back.
#[derive(Debug, Clone)]
pub enum NotificationsAnswer {
    Feed(Box<Feed>),
    Marked(MarkScope),
    Older,
    // Why: the notice has no page to lead to here, so its own detail shows.
    Stays {
        row: RowRef,
        stay: Stay,
    },
    // Why: `None` where the host has no push at all.
    Push(Option<PushStanding>),
    Refused {
        asked: NotificationsAsked,
        problem: NoticesProblem,
    },
}

/// What a host does for Notifications: lend the state and carry out a
/// request.
///
/// A host may answer from inside `request` (what it already holds, or a
/// refusal), so the reducer never touches the state a request concerns after
/// asking it.
pub trait NotificationsPort {
    fn notifications(&mut self) -> &mut NotificationsState;
    fn request(&mut self, request: NotificationsRequest);
}
