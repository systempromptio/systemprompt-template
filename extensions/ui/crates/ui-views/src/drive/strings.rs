//! Every word the Drive page shows, so the view bodies hold none.

use super::model::{DriveSort, EntryKind, EntrySync};
use systemprompt_screens::destinations::{DestinationAdmission, NotAdmittedReason};

// Why: an unadmitted Drive says why in one line, not a page.
#[must_use]
pub(crate) const fn not_admitted(admission: DestinationAdmission) -> Option<&'static str> {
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

pub(crate) const DRIVE: &str = "Drive";
pub(crate) const PATH: &str = "Folder path";
pub(crate) const ROOT: &str = "Drive";
pub(crate) const TREE: &str = "Documents and folders";
pub(crate) const LOADING: &str = "Loading the Drive";
pub(crate) const SEARCH: &str = "Search documents";
pub(crate) const SEARCH_HINT: &str = "Search";
pub(crate) const SORT: &str = "Sort";
pub(crate) const EXPAND: &str = "Show what is inside";
pub(crate) const COLLAPSE: &str = "Hide what is inside";
pub(crate) const LOAD_MORE: &str = "Load more documents";
pub(crate) const LOADING_MORE: &str = "More documents to load";
pub(crate) const EMPTY: &str = "No documents here.";
pub(crate) const OFFLINE_EMPTY: &str = "Nothing saved on this device yet.";
pub(crate) const NO_MATCHES: &str = "No matching documents.";
pub(crate) const OPEN_IN_BROWSER: &str = "Open in the browser";
pub(crate) const REVIEW_IN_BROWSER: &str = "Review in the browser";
pub(crate) const REVIEW_WHERE: &str =
    "Edits are accepted in the browser, where you are signed in as yourself.";
pub const PROPOSAL_LANDED: &str = "Proposed edit landed";
pub const PROPOSAL_DECLINED: &str = "Proposed edit declined";
pub(crate) const UNAVAILABLE: &str = "Drive unavailable";
pub(crate) const RETRY: &str = "Try again";
pub(crate) const NEXT_LOAD: &str = "Check the connection, then try again.";
pub(crate) const OFFLINE_TITLE: &str = "Offline";
pub(crate) const OFFLINE: &str = "New documents show when the connection returns";
pub(crate) const DENIED_TITLE: &str = "Drive blocked by policy";
pub(crate) const NEXT_DENIED: &str = "Ask an administrator for access to the Drive.";
pub(crate) const ASK_ACCESS: &str = "Ask for access";

pub(crate) const PREVIEW: &str = "Document preview";
pub(crate) const CLOSE_PREVIEW: &str = "Close the preview";
pub(crate) const PREVIEW_LOADING: &str = "Loading the document";
pub(crate) const NO_BODY: &str = "This document has no text to show here.";
pub(crate) const TRUNCATED: &str =
    "The preview stops here. Open the document in the browser to read the rest.";
pub(crate) const DETAILS: &str = "Details";
pub(crate) const REVISIONS: &str = "Revisions";
pub(crate) const NO_REVISIONS: &str = "No revisions recorded yet.";
pub(crate) const NEXT_PREVIEW: &str = "Open it in the browser instead.";

pub(crate) const SYNC: &str = "Sync";
pub(crate) const CONFLICT: &str = "Conflict";
pub(crate) const NOT_SYNCED: &str = "Not synced";
pub(crate) const SYNCED: &str = "Everything is in sync";
pub(crate) const SYNC_PAUSED: &str = "The sync waits for the connection";
pub(crate) const SYNCING: &str = "Syncing";
pub(crate) const RETRY_SYNC: &str = "Sync again";
pub(crate) const RESOLVE: &str = "Resolve";
pub(crate) const SHOW_ISSUES: &str = "Show";
pub(crate) const HIDE_ISSUES: &str = "Hide";
pub(crate) const FOLDED: &str = "\u{2026}";
pub(crate) const NEXT_CONFLICT: &str = "Choose which copy to keep.";
pub(crate) const NEXT_SYNC: &str = "The sync tries again on its own, or sync now.";

pub(crate) const SYNC_FOLDER: &str = "Sync folder";
pub(crate) const NO_FOLDER: &str = "Choose a folder to keep the Drive on this device.";
pub(crate) const CHOOSE_FOLDER: &str = "Choose folder";
pub(crate) const CHANGE_FOLDER: &str = "Change folder";
pub(crate) const STOP_SYNC: &str = "Stop syncing";
pub(crate) const NEXT_FOLDER: &str = "Choose the folder again.";

pub(crate) const COMMENTS: &str = "Comments";
pub(crate) const NO_COMMENTS: &str = "No comments on this document.";
pub(crate) const COMMENTS_LOADING: &str = "Loading the comments";
pub(crate) const RESOLVED: &str = "Resolved";
pub(crate) const REPLY: &str = "Reply";
pub(crate) const REPLY_FIELD: &str = "Your reply";
pub(crate) const SEND_REPLY: &str = "Send";
pub(crate) const CANCEL_REPLY: &str = "Cancel";
pub(crate) const RESOLVE_THREAD: &str = "Resolve";
pub(crate) const NEXT_THREAD: &str = "Try again, or open the document in the browser.";

#[must_use]
pub(crate) fn review_from(author: &str) -> String {
    format!("Review the change from {author} in the browser")
}

#[must_use]
pub(crate) fn syncs_to(path: &str) -> String {
    format!("Syncs to {path}")
}

#[must_use]
pub(crate) fn comment_label(author: &str, body: &str, ago: &str) -> String {
    format!("{author}, {ago}: {body}")
}

pub(crate) const fn sort(sort: DriveSort) -> &'static str {
    match sort {
        DriveSort::Updated => "Last updated",
        DriveSort::Name => "Name",
        DriveSort::Size => "Size",
    }
}

#[must_use]
pub(crate) fn sort_label(sort: DriveSort) -> String {
    format!("{SORT}: {}", self::sort(sort))
}

pub(crate) const fn kind(kind: EntryKind) -> &'static str {
    match kind {
        EntryKind::Folder => "Folder",
        EntryKind::Markdown => "Markdown document",
        EntryKind::Text => "Plain text",
        EntryKind::Code => "Source file",
        EntryKind::Image => "Image",
        EntryKind::Other => "File",
    }
}

pub(crate) const fn sync(sync: &EntrySync) -> &str {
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
pub(crate) fn modified(absolute: &str) -> String {
    format!("Modified {absolute}")
}

#[must_use]
pub(crate) fn denied(rule: Option<&str>) -> String {
    rule.map_or_else(
        || "Your organisation's policy keeps the Drive closed on this device".to_owned(),
        |rule| format!("The rule {rule} keeps the Drive closed on this device"),
    )
}

#[must_use]
pub(crate) fn saved(when: &str) -> String {
    format!("Showing the Drive as saved {when}")
}

#[must_use]
pub(crate) fn folded(names: &[&str]) -> String {
    format!("Folders between: {}", names.join(", "))
}

// Why: the collapsed tray's one line: how many documents need a look, and
// whether pressing it shows or hides them.
#[must_use]
pub(crate) fn issues_summary(conflicts: usize, failures: usize, open: bool) -> String {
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
pub(crate) fn problems(n: usize) -> String {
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
pub(crate) fn items(done: u64, total: Option<u64>) -> String {
    total.map_or_else(
        || count(done, "item", "items"),
        |total| format!("{} of {}", done, count(total, "item", "items")),
    )
}

#[must_use]
pub(crate) fn moved(done: u64, total: Option<u64>) -> String {
    total.map_or_else(
        || bytes(done),
        |total| format!("{} of {}", bytes(done), bytes(total)),
    )
}

#[must_use]
pub(crate) fn syncing(items: &str, moved: &str) -> String {
    format!("Syncing {items}, {moved}")
}

#[must_use]
pub(crate) fn conflicts(n: usize) -> String {
    if n == 1 {
        "1 document changed in two places".to_owned()
    } else {
        format!("{n} documents changed in two places")
    }
}

#[must_use]
pub(crate) fn failures(n: usize) -> String {
    if n == 1 {
        "1 document did not sync".to_owned()
    } else {
        format!("{n} documents did not sync")
    }
}

#[must_use]
pub(crate) fn revision(label: &str, by: &str, ago: &str) -> String {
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
