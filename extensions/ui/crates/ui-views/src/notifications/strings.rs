//! Every word the inbox and its toasts show, so the view bodies hold none.

use systemprompt_harness::client::screen::sidebar::DayBucket;

pub const INBOX: &str = "Inbox";
pub const LIST: &str = "Notifications";
pub const MARK_ALL: &str = "Mark all read";
pub const MORE: &str = "Show older";
pub const EMPTY: &str = "Nothing new";
pub const EMPTY_NEXT: &str = "Approvals, finished runs and mentions land here as they happen.";
pub const CHECK: &str = "Check again";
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

pub const CMD_OPEN: &str = "Open the focused notification";
pub const CMD_READ: &str = "Mark the focused notification read";
pub const CMD_ALL: &str = "Mark all notifications read";
pub const CMD_REFRESH: &str = "Refresh the inbox";
pub const CMD_MORE: &str = "Show older notifications";
pub const CMD_ASK: &str = "Ask for access to the inbox";
