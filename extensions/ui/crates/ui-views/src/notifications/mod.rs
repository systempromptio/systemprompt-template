//! Notifications: the inbox destination page (unread markers,
//!
//! rows grouped by day, each opening its subject at once) and the in-app toasts
//! for events that land while the app is open, through the kit's `ToastQueue`
//! in a polite live region.

mod bindings;
mod inbox;
#[cfg(test)]
mod locale_tests;
mod model;
mod opening;
mod push;
mod row;
mod strings;
mod toasts;

pub use bindings::{
    notification_bindings, notification_bindings_in, push_bindings, push_bindings_in,
};
pub use inbox::{INBOX_HEADING, INBOX_KEY, inbox};
pub use model::{InboxModel, Notice, NoticeMark, NotificationOpening, PushBanner, Subject};
pub use opening::{OPENING_KEY, opening, opening_in};
pub use strings::{NOT_STATED, closed, closed_in};
pub use toasts::{notice_toast_in, toasts, toasts_in};

use systemprompt_ui_components::reference::Reference;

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
    AllowPush,
    OpenPushSettings,
    RegisterPush,
    RevokePush,
    RetryMark,
    RetryOpening,
    CloseOpening,
    OpenReference(Reference),
}

/// How the inbox hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, NotificationIntent);
