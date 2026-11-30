//! Notifications: the inbox destination page (unread markers, a rolling
//! unread count, rows grouped by day, each opening its subject as a matched
//! flight) and the in-app toasts for events that land while the app is
//! open, through the kit's `ToastQueue` in a polite live region.

mod bindings;
mod inbox;
mod model;
mod row;
mod strings;
mod toasts;

pub use bindings::notification_bindings;
pub use inbox::{INBOX_HEADING, INBOX_KEY, inbox};
pub use model::{InboxModel, Notice, Subject, subject_match};
pub use toasts::{notice_toast, toasts};

use crate::transcript::RowRef;

/// What a press or a key in the inbox asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotificationIntent {
    Open(RowRef),
    MarkRead(RowRef),
    MarkAllRead,
    Refresh,
    LoadMore,
    AskForAccess,
}

/// How the inbox hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, NotificationIntent);
