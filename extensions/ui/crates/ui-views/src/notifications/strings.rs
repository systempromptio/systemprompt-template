//! Every word the inbox and its toasts show, so the view bodies hold none.

use systemprompt_screens::sidebar::DayBucket;

pub const INBOX: &str = "Inbox";
pub const LIST: &str = "Notifications";
pub const MARK_ALL: &str = "Mark all read";
pub const MORE: &str = "Show older";
pub const EMPTY: &str = "Nothing new.";
pub const UNAVAILABLE: &str = "Inbox unavailable";
pub const RETRY: &str = "Try again";
pub const TOASTS: &str = "Notifications while you work";
pub const OPEN: &str = "Open";
pub const UNREAD: &str = "Unread";

#[must_use]
pub fn unread(n: u64, capped: bool) -> String {
    match (n, capped) {
        (0, _) => "All read".to_owned(),
        (n, true) => format!("{n}+ unread"),
        (n, false) => format!("{n} unread"),
    }
}

#[must_use]
pub const fn day(bucket: DayBucket) -> &'static str {
    match bucket {
        DayBucket::Today => "Today",
        DayBucket::Yesterday => "Yesterday",
        DayBucket::PreviousWeek => "Previous 7 days",
        DayBucket::PreviousMonth => "Previous 30 days",
        DayBucket::Older => "Older",
    }
}

#[must_use]
pub fn row_label(title: &str, unread: bool) -> String {
    if unread {
        format!("{UNREAD}: {title}")
    } else {
        title.to_owned()
    }
}

pub const MARKING: &str = "Saving";
pub const MARK_REFUSED: &str = "Not saved";
pub const ACTION_FAILED: &str = "That change was not saved.";
pub const PUSH_ASK: &str = "Allow notifications to hear about approvals and finished runs.";
pub const PUSH_ALLOW: &str = "Allow";
pub const PUSH_DENIED: &str = "Notifications are off for this app.";
pub const PUSH_SETTINGS: &str = "Open settings";
pub const PUSH_UNAVAILABLE: &str = "This build cannot receive notifications.";
pub const PUSH_READY: &str = "This phone is not registered for notifications.";
pub const PUSH_REGISTER: &str = "Register";
pub const PUSH_REGISTERING: &str = "Registering this phone for notifications";
pub const PUSH_REVOKE: &str = "Stop";
pub const PUSH_REVOKED: &str = "Notifications are stopped on this phone.";
pub const PUSH_FAILED: &str = "This phone could not be registered for notifications.";
pub const PUSH_REFUSED: &str = "The notification token this phone gave was refused.";
pub const OPENING: &str = "Opening the notification";
pub const OPEN_UNKNOWN: &str = "This notification is no longer on the instance.";
pub const OPEN_FAILED: &str = "The notification could not be opened.";
pub const BACK_TO_INBOX: &str = "Back to the inbox";
pub const NOT_STATED: &str = "The instance has not said yet whether it offers this here.";

// Why: the title of the toast a press on a destination the instance does
// not offer raises, naming the destination.
#[must_use]
pub fn closed(destination: &str) -> String {
    format!("{destination} unavailable")
}

#[must_use]
pub fn push_registered(provider: &str, when: &str) -> String {
    format!("Registered for notifications through {provider} {when}.")
}

#[must_use]
pub fn open_unavailable(destination: &str) -> String {
    format!("This notification leads to {destination}, which this device does not offer.")
}

#[must_use]
pub fn action_failed(cause: &str) -> String {
    format!("{ACTION_FAILED} {cause}")
}

pub const CMD_OPEN: &str = "Open the focused notification";
pub const CMD_READ: &str = "Mark the focused notification read";
pub const CMD_ALL: &str = "Mark all notifications read";
pub const CMD_REFRESH: &str = "Refresh the inbox";
pub const CMD_MORE: &str = "Show older notifications";
pub const CMD_ASK: &str = "Ask for access to the inbox";
pub const CMD_ALLOW_PUSH: &str = "Allow notifications on this device";
pub const CMD_PUSH_SETTINGS: &str = "Open the system's notification settings";
pub const CMD_REGISTER_PUSH: &str = "Turn on push notifications";
pub const CMD_REVOKE_PUSH: &str = "Turn off push notifications";
pub const CMD_RETRY_MARK: &str = "Mark the notification read again";
pub const CMD_RETRY_OPENING: &str = "Open the notification again";
pub const CMD_CLOSE_OPENING: &str = "Back to the inbox";
