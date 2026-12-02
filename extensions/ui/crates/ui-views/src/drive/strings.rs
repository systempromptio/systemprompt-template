//! Every word the Drive page shows, so the view bodies hold none.

use super::model::{DriveSort, EntryKind, EntrySync};
use systemprompt_screens::destinations::{DestinationAdmission, NotAdmittedReason};

// Why: an unadmitted Drive says why in one line, not a page.
#[must_use]
pub const fn not_admitted(admission: DestinationAdmission) -> Option<&'static str> {
    match admission {
        DestinationAdmission::Admitted | DestinationAdmission::Unstated => None,
        DestinationAdmission::NotAdmitted(NotAdmittedReason::HarnessWithheld) => {
            Some("This instance does not serve this app; an administrator can enable it.")
        },
        DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted) => {
            Some("This instance has no Drive extension; an administrator can enable it.")
        },
    }
}

pub const DRIVE: &str = "Drive";
pub const PATH: &str = "Folder path";
pub const ROOT: &str = "Drive";
pub const TREE: &str = "Documents and folders";
pub const LOADING: &str = "Loading the Drive";
pub const SEARCH: &str = "Search documents";
pub const SEARCH_HINT: &str = "Search";
pub const SORT: &str = "Sort";
pub const EXPAND: &str = "Show what is inside";
pub const COLLAPSE: &str = "Hide what is inside";
pub const LOAD_MORE: &str = "Load more documents";
pub const LOADING_MORE: &str = "More documents to load";
pub const EMPTY: &str = "No documents here.";
pub const OFFLINE_EMPTY: &str = "Nothing saved on this device yet.";
pub const NO_MATCHES: &str = "No matching documents.";
pub const OPEN_IN_BROWSER: &str = "Open in the browser";
pub const REVIEW_IN_BROWSER: &str = "Review in the browser";
pub const REVIEW_WHERE: &str =
    "Edits are accepted in the browser, where you are signed in as yourself.";
pub const PROPOSAL_LANDED: &str = "Proposed edit landed";
pub const PROPOSAL_DECLINED: &str = "Proposed edit declined";
pub const UNAVAILABLE: &str = "Drive unavailable";
pub const RETRY: &str = "Try again";
pub const NEXT_LOAD: &str = "Check the connection, then try again.";
pub const OFFLINE_TITLE: &str = "Offline";
pub const OFFLINE: &str = "New documents show when the connection returns";
pub const DENIED_TITLE: &str = "Drive blocked by policy";
pub const NEXT_DENIED: &str = "Ask an administrator for access to the Drive.";
pub const ASK_ACCESS: &str = "Ask for access";

pub const PREVIEW: &str = "Document preview";
pub const CLOSE_PREVIEW: &str = "Close the preview";
pub const PREVIEW_LOADING: &str = "Loading the document";
pub const NO_BODY: &str = "This document has no text to show here.";
pub const TRUNCATED: &str =
    "The preview stops here. Open the document in the browser to read the rest.";
pub const DETAILS: &str = "Details";
pub const REVISIONS: &str = "Revisions";
pub const NO_REVISIONS: &str = "No revisions recorded yet.";
pub const NEXT_PREVIEW: &str = "Open it in the browser instead.";

pub const SYNC: &str = "Sync";
pub const CONFLICT: &str = "Conflict";
pub const NOT_SYNCED: &str = "Not synced";
pub const SYNCED: &str = "Everything is in sync";
pub const SYNC_PAUSED: &str = "The sync waits for the connection";
pub const SYNCING: &str = "Syncing";
pub const RETRY_SYNC: &str = "Sync again";
pub const RESOLVE: &str = "Resolve";
pub const SHOW_ISSUES: &str = "Show";
pub const HIDE_ISSUES: &str = "Hide";
pub const FOLDED: &str = "\u{2026}";
pub const NEXT_CONFLICT: &str = "Choose which copy to keep.";
pub const NEXT_SYNC: &str = "The sync tries again on its own, or sync now.";

pub const SYNC_FOLDER: &str = "Sync folder";
pub const NO_FOLDER: &str = "Choose a folder to keep the Drive on this device.";
pub const CHOOSE_FOLDER: &str = "Choose folder";
pub const CHANGE_FOLDER: &str = "Change folder";
pub const STOP_SYNC: &str = "Stop syncing";
pub const NEXT_FOLDER: &str = "Choose the folder again.";

pub const COMMENTS: &str = "Comments";
pub const NO_COMMENTS: &str = "No comments on this document.";
pub const COMMENTS_LOADING: &str = "Loading the comments";
pub const RESOLVED: &str = "Resolved";
pub const REPLY: &str = "Reply";
pub const REPLY_FIELD: &str = "Your reply";
pub const SEND_REPLY: &str = "Send";
pub const CANCEL_REPLY: &str = "Cancel";
pub const RESOLVE_THREAD: &str = "Resolve";
pub const NEXT_THREAD: &str = "Try again, or open the document in the browser.";

#[must_use]
pub fn review_from(author: &str) -> String {
    format!("Review the change from {author} in the browser")
}

#[must_use]
pub fn syncs_to(path: &str) -> String {
    format!("Syncs to {path}")
}

#[must_use]
pub fn comment_label(author: &str, body: &str, ago: &str) -> String {
    format!("{author}, {ago}: {body}")
}

pub const fn sort(sort: DriveSort) -> &'static str {
    match sort {
        DriveSort::Updated => "Last updated",
        DriveSort::Name => "Name",
        DriveSort::Size => "Size",
    }
}

#[must_use]
pub fn sort_label(sort: DriveSort) -> String {
    format!("{SORT}: {}", self::sort(sort))
}

pub const fn kind(kind: EntryKind) -> &'static str {
    match kind {
        EntryKind::Folder => "Folder",
        EntryKind::Markdown => "Markdown document",
        EntryKind::Text => "Plain text",
        EntryKind::Code => "Source file",
        EntryKind::Image => "Image",
        EntryKind::Other => "File",
    }
}

pub fn sync(sync: &EntrySync) -> &str {
    match sync {
        EntrySync::Synced => "In sync",
        EntrySync::Syncing => "Syncing",
        EntrySync::Pending => "Waiting to sync",
        EntrySync::Conflict => "Changed in two places",
        EntrySync::Failed { .. } => "Not synced",
        EntrySync::CloudOnly => "Only in the Drive",
    }
}

#[must_use]
pub fn modified(absolute: &str) -> String {
    format!("Modified {absolute}")
}

#[must_use]
pub fn denied(rule: Option<&str>) -> String {
    rule.map_or_else(
        || "Your organisation's policy keeps the Drive closed on this device".to_owned(),
        |rule| format!("The rule {rule} keeps the Drive closed on this device"),
    )
}

#[must_use]
pub fn saved(when: &str) -> String {
    format!("Showing the Drive as saved {when}")
}

#[must_use]
pub fn folded(names: &[&str]) -> String {
    format!("Folders between: {}", names.join(", "))
}

// Why: the collapsed tray's one line: how many documents need a look, and
// whether pressing it shows or hides them.
#[must_use]
pub fn issues_summary(conflicts: usize, failures: usize, open: bool) -> String {
    let mut parts = Vec::new();
    if conflicts > 0 {
        parts.push(self::conflicts(conflicts));
    }
    if failures > 0 {
        parts.push(self::failures(failures));
    }
    let verb = if open { HIDE_ISSUES } else { SHOW_ISSUES };
    format!("{}. {verb}", parts.join(", "))
}

#[must_use]
pub fn problems(n: usize) -> String {
    if n == 1 {
        "1 problem".to_owned()
    } else {
        format!("{n} problems")
    }
}

#[must_use]
pub fn count(n: u64, one: &str, many: &str) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    format!("{out} {}", if n == 1 { one } else { many })
}

#[must_use]
pub fn bytes(n: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if n < 1024 {
        return format!("{n} B");
    }
    let mut value = n as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

// Why: the calm line under the tree while a sync runs; the totals join only
// once the sync has listed what it moves.
#[must_use]
pub fn items(done: u64, total: Option<u64>) -> String {
    total.map_or_else(
        || count(done, "item", "items"),
        |total| format!("{} of {}", done, count(total, "item", "items")),
    )
}

#[must_use]
pub fn moved(done: u64, total: Option<u64>) -> String {
    total.map_or_else(
        || bytes(done),
        |total| format!("{} of {}", bytes(done), bytes(total)),
    )
}

#[must_use]
pub fn syncing(items: &str, moved: &str) -> String {
    format!("Syncing {items}, {moved}")
}

#[must_use]
pub fn conflicts(n: usize) -> String {
    if n == 1 {
        "1 document changed in two places".to_owned()
    } else {
        format!("{n} documents changed in two places")
    }
}

#[must_use]
pub fn failures(n: usize) -> String {
    if n == 1 {
        "1 document did not sync".to_owned()
    } else {
        format!("{n} documents did not sync")
    }
}

#[must_use]
pub fn revision(label: &str, by: &str, ago: &str) -> String {
    format!("{label}, {by}, {ago}")
}

// Why: lists say times relative; the row's label carries the absolute one.
#[must_use]
pub fn ago(ms: i64) -> String {
    let minutes = ms / 60_000;
    match minutes {
        i64::MIN..=0 => "just now".to_owned(),
        1..=59 => format!("{minutes} min ago"),
        60..=1439 => format!("{} h ago", minutes / 60),
        _ => format!("{} d ago", minutes / 1440),
    }
}
