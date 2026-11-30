//! Every word the frame shows, so the view bodies hold none.

use systemprompt_device::view::SyncErrorKind;
use systemprompt_harness::client::screen::governance::{Ago, Fix, InstanceName, SyncLine};
use systemprompt_harness::client::screen::sidebar::{DayBucket, EmptyList};

pub const TITLE_BAR: &str = "Title bar";
pub const WINDOW_CONTROLS: &str = "Window controls";
pub const SHOW_SIDEBAR: &str = "Show sidebar";
pub const HIDE_SIDEBAR: &str = "Hide sidebar";
pub const NO_PROJECT: &str = "No project";
pub const SWITCH_PROJECT: &str = "Switch project";
pub const OPEN_PROJECT: &str = "Open a folder";
pub const SIGNED_OUT: &str = "Not signed in";
pub const INSTANCE: &str = "Instance";
pub const BACK_TO_SESSION: &str = "Back to the session";
pub const PRODUCT: &str = "systemprompt";
pub const SYNC_ISSUE: &str = "Sync issue";

pub const SIDEBAR: &str = "Sidebar";
pub const SESSION_LIST: &str = "Session list";
pub const NEW_SESSION: &str = "New session";
pub const UNTITLED: &str = "Untitled session";
pub const RUNNING: &str = "Running";
pub const SHOW_SUBTASKS: &str = "Show subtasks";
pub const HIDE_SUBTASKS: &str = "Hide subtasks";
pub const LOADING_SESSIONS: &str = "Loading sessions";
pub const NO_SESSIONS: &str = "No sessions yet";
pub const NO_MATCHES: &str = "No sessions match your search";
pub const NO_MATCHES_BODY: &str = "Try other words, or clear the search.";
pub const CLEAR_SEARCH: &str = "Clear search";

pub const SESSION_HEADER: &str = "Session header";
pub const LOADING_SESSION: &str = "Loading session";
pub const MISSING: &str = "Session not found";
pub const MISSING_BODY: &str = "It was deleted, or it belongs to another project. Start a new session or pick one from the list.";
pub const RETRYING: &str = "Retrying";
pub const FAILED: &str = "Last run failed";
pub const REVERTED: &str = "Reverted";
pub const SUBAGENT: &str = "Subagent";
pub const CHANGES: &str = "Changes";
pub const OPEN_CHANGES: &str = "Opens the session details";

pub const GROUP_GENERAL: &str = "General";
pub const GROUP_SESSIONS: &str = "Sessions";
pub const GROUP_VIEW: &str = "View";
pub const CMD_PALETTE: &str = "Command palette";
pub const CMD_TOGGLE_SIDEBAR: &str = "Sidebar visibility";
pub const CMD_OPEN_SESSION: &str = "Open the focused session";
pub const CMD_TOGGLE_SUBTASKS: &str = "Subtasks of the focused session";
pub const CMD_INSTANCE: &str = "Instance details";
pub const CMD_STATUS: &str = "Sync and governance status";
pub const STATUS_OPEN: &str = "Opens the sync and governance line";
pub const CMD_FIX_SYNC: &str = "Sync retry";
pub const CMD_INSPECTOR: &str = "Details panel";
pub const CMD_OPEN_DESTINATION: &str = "Go to a destination";
pub const GROUP_GO: &str = "Go to";
pub const SHOW_DETAILS: &str = "Show details";
pub const HIDE_DETAILS: &str = "Hide details";
pub const DETAILS: &str = "Details";
pub const DESTINATIONS: &str = "Destinations";
pub const ACCOUNT: &str = "Account and instance";
pub const CLOSE_SIDEBAR: &str = "Close sidebar";
pub const SEARCH: &str = "Search";
pub const READING: &str = "Conversation";
pub const COMPOSER: &str = "Composer";

// Why: the empty states name the key that does what their button does, so
// a person learns it where they need it.
#[must_use]
pub fn no_sessions_body(shortcut: Option<&str>) -> String {
    match shortcut {
        Some(keys) => format!("Start one with {keys}, or with the button below."),
        None => "Start one with the button below.".to_owned(),
    }
}

#[must_use]
pub fn model(name: &str) -> String {
    format!("Model: {name}")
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
pub const fn empty(list: EmptyList) -> (&'static str, &'static str) {
    match list {
        EmptyList::Loading => (LOADING_SESSIONS, ""),
        EmptyList::NoSessions => (NO_SESSIONS, ""),
        EmptyList::NoMatches => (NO_MATCHES, NO_MATCHES_BODY),
    }
}

#[must_use]
pub fn instance(name: &InstanceName) -> String {
    match name {
        InstanceName::Label(label) => label.clone(),
        InstanceName::Host(host) => host.clone(),
        InstanceName::LabelAndHost { label, host } => format!("{label} ({host})"),
    }
}

fn ago(ago: Ago) -> String {
    match ago {
        Ago::JustNow => "just now".to_owned(),
        Ago::Minutes(n) => format!("{n} min ago"),
        Ago::Hours(n) => format!("{n} h ago"),
        Ago::Days(n) => format!("{n} d ago"),
    }
}

const fn cause(kind: SyncErrorKind) -> &'static str {
    match kind {
        SyncErrorKind::Unreachable => "the instance is unreachable",
        SyncErrorKind::RateLimited => "the instance is rate limiting",
        SyncErrorKind::Refused => "the instance refused the sign-in",
        SyncErrorKind::KeyChanged => "the instance's key changed",
        SyncErrorKind::BadSignature => "a signature did not verify",
        SyncErrorKind::Stale => "the instance sent stale data",
        SyncErrorKind::Invalid => "the instance sent data that did not parse",
        SyncErrorKind::Insecure => "the connection is not secure",
        SyncErrorKind::Service => "the instance had an error",
    }
}

#[must_use]
pub fn sync(line: SyncLine) -> String {
    match line {
        SyncLine::Failed {
            kind: SyncErrorKind::Unreachable,
            ago: at,
        } => format!(
            "Offline since {}: {}",
            ago(at),
            cause(SyncErrorKind::Unreachable)
        ),
        SyncLine::Failed { kind, ago: at } => format!("Sync failed {}: {}", ago(at), cause(kind)),
        other => sync_short(other),
    }
}

// Why: the line beside the dot in the title bar; a failure's cause is a
// sentence of its own (the banner on a compact width, the bar's tail on a
// regular one), so the short line says only that it failed and when.
#[must_use]
pub fn sync_short(line: SyncLine) -> String {
    match line {
        SyncLine::SignedOut => SIGNED_OUT.to_owned(),
        SyncLine::Inactive => "Not the active instance".to_owned(),
        SyncLine::NoSync => "Not synced yet".to_owned(),
        SyncLine::Waiting => "Waiting to sync".to_owned(),
        SyncLine::Syncing => "Syncing".to_owned(),
        SyncLine::Synced { ago: at } => format!("Synced {}", ago(at)),
        SyncLine::Failed {
            kind: SyncErrorKind::Unreachable,
            ago: at,
        } => format!("Offline since {}", ago(at)),
        SyncLine::Failed { ago: at, .. } => format!("Sync failed {}", ago(at)),
    }
}

#[must_use]
pub fn sync_cause(line: SyncLine) -> Option<String> {
    match line {
        SyncLine::Failed { kind, .. } => Some(capitalised(cause(kind))),
        _ => None,
    }
}

fn capitalised(words: &str) -> String {
    let mut chars = words.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect::<String>() + "."
    })
}

#[must_use]
pub const fn fix(fix: Fix) -> &'static str {
    match fix {
        Fix::SyncNow | Fix::Wait => "Retry",
        Fix::SignIn => "Sign in",
        Fix::ReviewKey => "Review key",
        Fix::AskAdministrator => "Details",
    }
}

#[must_use]
pub fn attempt(attempt: u32) -> String {
    format!("{RETRYING}, attempt {attempt}")
}

#[must_use]
pub fn added(n: u64) -> String {
    format!("+{n}")
}

#[must_use]
pub fn removed(n: u64) -> String {
    format!("-{n}")
}

#[must_use]
pub fn files(n: u64) -> String {
    if n == 1 {
        "1 file".to_owned()
    } else {
        format!("{n} files")
    }
}
