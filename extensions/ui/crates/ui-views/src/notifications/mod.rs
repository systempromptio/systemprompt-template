//! Notifications: the inbox destination page (unread markers, rows grouped
//! by day, each opening its subject at once) and the in-app toasts for events
//! that land while the app is open, through the kit's `ToastQueue` in a polite
//! live region.

mod bindings;
mod inbox;
mod model;
mod opening;
mod push;
mod row;
mod strings;
mod toasts;

pub use bindings::notification_bindings;
pub use inbox::{INBOX_HEADING, INBOX_KEY, inbox};
pub use model::{InboxModel, Notice, NoticeMark, Opening, PushBanner, Subject};
pub use opening::{OPENING_KEY, opening};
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
    /// Show the system's prompt to allow notifications.
    AllowPush,
    /// Open the system's notification settings for this app.
    OpenPushSettings,
    RegisterPush,
    RevokePush,
    /// Send the refused mark again.
    RetryMark,
    /// Resolve the notification being opened again.
    RetryOpening,
    /// Leave a notification that cannot be opened, back to the feed.
    CloseOpening,
}

/// How the inbox hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, NotificationIntent);
