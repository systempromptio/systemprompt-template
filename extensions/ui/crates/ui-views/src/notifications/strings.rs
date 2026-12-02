//! Every word the inbox and its toasts show, so the view bodies hold none.

use systemprompt_screens::sidebar::DayBucket;

pub(crate) const INBOX: &str = "Inbox";
pub(crate) const LIST: &str = "Notifications";
pub(crate) const MARK_ALL: &str = "Mark all read";
pub(crate) const MORE: &str = "Show older";
pub(crate) const EMPTY: &str = "Nothing new.";
pub(crate) const UNAVAILABLE: &str = "Inbox unavailable";
pub(crate) const RETRY: &str = "Try again";
pub(crate) const TOASTS: &str = "Notifications while you work";
pub(crate) const OPEN: &str = "Open";
pub(crate) const UNREAD: &str = "Unread";

#[must_use]
pub(crate) fn unread(n: u64, capped: bool) -> String {
    match (n, capped) {
        (0, _) => "All read".to_owned(),
        (n, true) => format!("{n}+ unread"),
        (n, false) => format!("{n} unread"),
    }
}

#[must_use]
pub(crate) const fn day(bucket: DayBucket) -> &'static str {
    match bucket {
        DayBucket::Today => "Today",
        DayBucket::Yesterday => "Yesterday",
        DayBucket::PreviousWeek => "Previous 7 days",
        DayBucket::PreviousMonth => "Previous 30 days",
        DayBucket::Older => "Older",
    }
}

#[must_use]
pub(crate) fn row_label(title: &str, unread: bool) -> String {
    if unread {
        format!("{UNREAD}: {title}")
    } else {
        title.to_owned()
    }
}

pub(crate) const MARKING: &str = "Saving";
pub(crate) const MARK_REFUSED: &str = "Not saved";
pub(crate) const ACTION_FAILED: &str = "That change was not saved.";
pub(crate) const PUSH_ASK: &str = "Allow notifications to hear about approvals and finished runs.";
pub(crate) const PUSH_ALLOW: &str = "Allow";
pub(crate) const PUSH_DENIED: &str = "Notifications are off for this app.";
pub(crate) const PUSH_SETTINGS: &str = "Open settings";
pub(crate) const PUSH_UNAVAILABLE: &str = "This build cannot receive notifications.";
pub(crate) const PUSH_READY: &str = "This phone is not registered for notifications.";
pub(crate) const PUSH_REGISTER: &str = "Register";
pub(crate) const PUSH_REGISTERING: &str = "Registering this phone for notifications";
pub(crate) const PUSH_REVOKE: &str = "Stop";
pub(crate) const PUSH_REVOKED: &str = "Notifications are stopped on this phone.";
pub(crate) const PUSH_FAILED: &str = "This phone could not be registered for notifications.";
pub(crate) const PUSH_REFUSED: &str = "The notification token this phone gave was refused.";
pub(crate) const OPENING: &str = "Opening the notification";
pub(crate) const OPEN_UNKNOWN: &str = "This notification is no longer on the instance.";
pub(crate) const OPEN_FAILED: &str = "The notification could not be opened.";
pub(crate) const BACK_TO_INBOX: &str = "Back to the inbox";
pub const NOT_STATED: &str = "The instance has not said yet whether it offers this here.";

// Why: the title of the toast a press on a destination the instance does
// not offer raises, naming the destination.
#[must_use]
pub fn closed(destination: &str) -> String {
    format!("{destination} unavailable")
}

#[must_use]
pub(crate) fn push_registered(provider: &str, when: &str) -> String {
    format!("Registered for notifications through {provider} {when}.")
}

#[must_use]
pub(crate) fn open_unavailable(destination: &str) -> String {
    format!("This notification leads to {destination}, which this device does not offer.")
}

#[must_use]
pub(crate) fn action_failed(cause: &str) -> String {
    format!("{ACTION_FAILED} {cause}")
}

pub(crate) const CMD_OPEN: &str = "Open the focused notification";
pub(crate) const CMD_READ: &str = "Mark the focused notification read";
pub(crate) const CMD_ALL: &str = "Mark all notifications read";
pub(crate) const CMD_REFRESH: &str = "Refresh the inbox";
pub(crate) const CMD_MORE: &str = "Show older notifications";
pub(crate) const CMD_ASK: &str = "Ask for access to the inbox";
pub(crate) const CMD_ALLOW_PUSH: &str = "Allow notifications on this device";
pub(crate) const CMD_OS_PUSH: &str = "Open the system's notification settings";
pub(crate) const CMD_REGISTER_PUSH: &str = "Turn on push notifications";
pub(crate) const CMD_REVOKE_PUSH: &str = "Turn off push notifications";
pub(crate) const CMD_RETRY_MARK: &str = "Mark the notification read again";
pub(crate) const CMD_RETRY_OPENING: &str = "Open the notification again";
pub(crate) const CMD_CLOSE_OPENING: &str = "Back to the inbox";
