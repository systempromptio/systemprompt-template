//! Every word the frame shows, so the view bodies hold none.

use systemprompt_screens::governance::{Ago, Fix, InstanceName, SyncFailure, SyncLine};
use systemprompt_screens::sidebar::{DayBucket, EmptyList};

pub(crate) const TITLE_BAR: &str = "Title bar";
pub(crate) const WINDOW_CONTROLS: &str = "Window controls";
pub(crate) const NO_PROJECT: &str = "No project";
pub(crate) const SWITCH_PROJECT: &str = "Switch project";
pub(crate) const OPEN_PROJECT: &str = "Open a folder";
pub(crate) const SIGNED_OUT: &str = "Not signed in";
pub(crate) const PRODUCT: &str = "systemprompt";

pub(crate) const SIDEBAR: &str = "Sidebar";
pub(crate) const SESSION_LIST: &str = "Session list";
pub(crate) const NEW_SESSION: &str = "New session";
pub(crate) const UNTITLED: &str = "Untitled session";
pub(crate) const LOAD_MORE: &str = "Load more sessions";
pub(crate) const LOADING_MORE: &str = "Loading more sessions";

#[must_use]
pub(crate) fn waiting_approvals(n: u32) -> String {
    if n == 1 {
        "1 approval waiting".to_owned()
    } else {
        format!("{n} approvals waiting")
    }
}

// Why: the mode's own name, capitalised, as the chip on a session row.
#[must_use]
pub(crate) fn mode(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
pub(crate) const RUNNING: &str = "Running";
pub(crate) const SHOW_SUBTASKS: &str = "Show subtasks";
pub(crate) const HIDE_SUBTASKS: &str = "Hide subtasks";
pub(crate) const LOADING_SESSIONS: &str = "Loading sessions";
pub(crate) const NO_SESSIONS: &str = "No sessions yet";
pub(crate) const NO_MATCHES: &str = "No sessions match";
pub(crate) const CLEAR_SEARCH: &str = "Clear search";
pub(crate) const RETRY_SESSIONS: &str = "Reload sessions";
pub(crate) const SESSIONS_FAILED: &str = "Sessions did not load";
pub(crate) const OPEN_PALETTE: &str = "Command palette";

#[must_use]
pub(crate) fn sessions_failed(cause: &str) -> String {
    format!("{SESSIONS_FAILED}: {cause}")
}

pub(crate) const SESSION_HEADER: &str = "Session header";
pub(crate) const LOADING_SESSION: &str = "Loading session";
pub(crate) const MISSING: &str = "Session not found";
pub(crate) const RETRYING: &str = "Retrying";
pub(crate) const FAILED: &str = "Last run failed";
pub(crate) const OPEN_CHANGES: &str = "Opens the session details";

pub(crate) const GROUP_GENERAL: &str = "General";
pub(crate) const GROUP_SESSIONS: &str = "Sessions";
pub(crate) const GROUP_VIEW: &str = "View";
pub(crate) const CMD_PALETTE: &str = "Command palette";
pub(crate) const CMD_TOGGLE_SIDEBAR: &str = "Sidebar visibility";
pub(crate) const CMD_OPEN_SESSION: &str = "Open the focused session";
pub(crate) const CMD_TOGGLE_SUBTASKS: &str = "Subtasks of the focused session";
pub(crate) const CMD_INSTANCE: &str = "Instance details";
pub(crate) const CMD_STATUS: &str = "Sync and governance status";
pub(crate) const STATUS_OPEN: &str = "Opens the sync and governance line";
pub(crate) const CMD_FIX_SYNC: &str = "Sync retry";
pub(crate) const CMD_OPEN_DESTINATION: &str = "Go to a destination";
pub(crate) const GROUP_GO: &str = "Go to";
pub(crate) const DETAILS: &str = "Details";
pub(crate) const DESTINATIONS: &str = "Destinations";
pub(crate) const NOT_CONNECTED: &str = "Shows once this app is connected to an instance.";
pub(crate) const NO_HARNESS: &str =
    "This instance does not serve this app; an administrator can enable it.";
pub(crate) const NO_EXTENSION: &str =
    "This instance does not offer it; an administrator can enable it.";
pub(crate) const NOT_GRANTED: &str = "Your account may not open it here; ask an administrator.";
pub(crate) const TURNED_OFF: &str = "Turned off on this instance; an administrator can turn it on.";
pub(crate) const ACCOUNT: &str = "Account and instance";
pub(crate) const CLOSE_SIDEBAR: &str = "Close sidebar";
pub(crate) const SEARCH: &str = "Search";
pub(crate) const READING: &str = "Conversation";
pub(crate) const COMPOSER: &str = "Composer";
pub(crate) const HOME: &str = "Home";
pub(crate) const OPEN_SESSIONS: &str = "Open sessions";
pub(crate) const CLOSE_SESSION: &str = "Close session";
pub(crate) const CMD_HOME: &str = "Home";
pub(crate) const CMD_CLOSE_TAB: &str = "Close the session in view";
pub(crate) const CMD_NEXT_TAB: &str = "Next open session";
pub(crate) const CMD_PREVIOUS_TAB: &str = "Previous open session";
pub(crate) const CMD_GO_INBOX: &str = "Inbox";
pub(crate) const CMD_GO_DRIVE: &str = "Drive";
pub(crate) const CMD_GO_BRAIN: &str = "Brain";
pub(crate) const CMD_GO_GOVERNANCE: &str = "Governance";
pub(crate) const CMD_GO_SETTINGS: &str = "Settings";
pub(crate) const ACCOUNT_MENU: &str = "Account";
pub(crate) const MENU_SETTINGS: &str = "Settings";
pub(crate) const MENU_SWITCH_INSTANCE: &str = "Switch instance";
pub(crate) const MENU_SIGN_OUT: &str = "Sign out";
pub(crate) const FACT_PROJECT: &str = "Project";
pub(crate) const FACT_MODEL: &str = "Model";
pub(crate) const FACT_MODE: &str = "Mode";
pub(crate) const FACT_TOKENS: &str = "Tokens";
pub(crate) const FACT_COST: &str = "Cost";
pub(crate) const FACT_GOVERNANCE: &str = "Governance";
pub(crate) const FACT_TODOS: &str = "Todos";
pub(crate) const NO_TODOS: &str = "No todos in this session";
pub(crate) const SESSION_MENU: &str = "Session actions";
pub(crate) const MENU_COMPACT: &str = "Compact";
pub(crate) const MENU_DELETE: &str = "Delete";
pub(crate) const MENU_CLOSE: &str = "Close";
pub(crate) const MENU_CLOSE_OTHERS: &str = "Close others";
pub(crate) const CANCEL: &str = "Cancel";
pub(crate) const DELETE_SESSION_BODY: &str =
    "Its messages are deleted from this device. This cannot be undone.";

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
pub(crate) const fn empty(list: EmptyList) -> &'static str {
    match list {
        EmptyList::Loading => LOADING_SESSIONS,
        EmptyList::NoSessions => NO_SESSIONS,
        EmptyList::NoMatches => NO_MATCHES,
    }
}

#[must_use]
pub(crate) fn instance(name: &InstanceName) -> String {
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

const fn cause(kind: SyncFailure) -> &'static str {
    match kind {
        SyncFailure::Unreachable => "the instance is unreachable",
        SyncFailure::RateLimited => "the instance is rate limiting",
        SyncFailure::Refused => "the instance refused the sign-in",
        SyncFailure::KeyChanged => "the instance's key changed",
        SyncFailure::BadSignature => "a signature did not verify",
        SyncFailure::Stale => "the instance sent stale data",
        SyncFailure::Invalid => "the instance sent data that did not parse",
        SyncFailure::Insecure => "the connection is not secure",
        SyncFailure::Service => "the instance had an error",
        SyncFailure::HarnessHostWithheld => "the instance does not serve the desktop app",
        SyncFailure::HarnessNotEnabledForUser => "the desktop app is not enabled for this account",
    }
}

#[must_use]
pub(crate) fn sync(line: SyncLine) -> String {
    match line {
        SyncLine::Failed {
            kind: SyncFailure::Unreachable,
            ago: at,
        } => format!(
            "Offline since {}: {}",
            ago(at),
            cause(SyncFailure::Unreachable)
        ),
        SyncLine::Failed { kind, ago: at } => format!("Sync failed {}: {}", ago(at), cause(kind)),
        other => sync_short(other),
    }
}

// Why: the line beside the dot in the title bar; a failure's cause is a
// sentence of its own (the banner on a compact width, the bar's tail on a
// regular one), so the short line says only that it failed and when.
#[must_use]
pub(crate) fn sync_short(line: SyncLine) -> String {
    match line {
        SyncLine::SignedOut => SIGNED_OUT.to_owned(),
        SyncLine::Inactive => "Not the active instance".to_owned(),
        SyncLine::NoSync => "Not synced yet".to_owned(),
        SyncLine::Waiting => "Waiting to sync".to_owned(),
        SyncLine::Syncing => "Syncing".to_owned(),
        SyncLine::Synced { ago: at } => format!("Synced {}", ago(at)),
        SyncLine::Failed {
            kind: SyncFailure::Unreachable,
            ago: at,
        } => format!("Offline since {}", ago(at)),
        SyncLine::Failed { ago: at, .. } => format!("Sync failed {}", ago(at)),
    }
}

#[must_use]
pub(crate) const fn fix(fix: Fix) -> &'static str {
    match fix {
        Fix::SyncNow | Fix::Wait => "Retry",
        Fix::SignIn => "Sign in",
        Fix::ReviewKey => "Review key",
        Fix::AskAdministrator => "Details",
    }
}

#[must_use]
pub(crate) fn delete_session(title: &str) -> String {
    format!("Delete “{title}”?")
}

#[must_use]
pub(crate) fn todo_progress(done: usize, total: usize) -> String {
    format!("{done} of {total}")
}

#[must_use]
pub(crate) fn attempt(attempt: u32) -> String {
    format!("{RETRYING}, attempt {attempt}")
}

#[must_use]
pub(crate) fn added(n: u64) -> String {
    format!("+{n}")
}

#[must_use]
pub(crate) fn removed(n: u64) -> String {
    format!("-{n}")
}

#[must_use]
pub(crate) fn changes(files_changed: u64, added_lines: u64, removed_lines: u64) -> String {
    format!(
        "Changes: {}, {} {}",
        files(files_changed),
        added(added_lines),
        removed(removed_lines)
    )
}

#[must_use]
pub(crate) fn count(label: &str, n: u64) -> String {
    format!("{label}, {n}")
}

// Why: a token figure grouped in thousands, so a long run reads at a glance.
#[must_use]
pub(crate) fn tokens(n: u64) -> String {
    let digits = n.to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(c);
    }
    grouped
}

// Why: the store prices in millionths of a dollar; four places keep a
// cheap run from reading as nothing.
#[must_use]
pub(crate) fn cost(microdollars: i64) -> String {
    let sign = if microdollars < 0 { "-" } else { "" };
    let n = microdollars.unsigned_abs();
    format!("{sign}${}.{:04}", n / 1_000_000, (n % 1_000_000) / 100)
}

#[must_use]
pub(crate) fn files(n: u64) -> String {
    if n == 1 {
        "1 file".to_owned()
    } else {
        format!("{n} files")
    }
}
