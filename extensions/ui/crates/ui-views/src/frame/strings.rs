//! Every word the frame shows, so the view bodies hold none.

use systemprompt_screens::governance::{Ago, Fix, InstanceName, SyncFailure, SyncLine};
use systemprompt_screens::sidebar::{DayBucket, EmptyList};

pub const TITLE_BAR: &str = "Title bar";
pub const WINDOW_CONTROLS: &str = "Window controls";
pub const SHOW_SIDEBAR: &str = "Show sidebar";
pub const HIDE_SIDEBAR: &str = "Hide sidebar";
pub const NO_PROJECT: &str = "No project";
pub const SWITCH_PROJECT: &str = "Switch project";
pub const OPEN_PROJECT: &str = "Open a folder";
pub const SIGNED_OUT: &str = "Not signed in";
pub const BACK_TO_SESSION: &str = "Back to the session";
pub const PRODUCT: &str = "systemprompt";

pub const SIDEBAR: &str = "Sidebar";
pub const SESSION_LIST: &str = "Session list";
pub const NEW_SESSION: &str = "New session";
pub const UNTITLED: &str = "Untitled session";
pub const LOAD_MORE: &str = "Load more sessions";
pub const LOADING_MORE: &str = "Loading more sessions";

#[must_use]
pub fn waiting_approvals(n: u32) -> String {
    if n == 1 {
        "1 approval waiting".to_owned()
    } else {
        format!("{n} approvals waiting")
    }
}

// Why: the mode's own name, capitalised, as the chip on a session row.
#[must_use]
pub fn mode(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
pub const RUNNING: &str = "Running";
pub const SHOW_SUBTASKS: &str = "Show subtasks";
pub const HIDE_SUBTASKS: &str = "Hide subtasks";
pub const LOADING_SESSIONS: &str = "Loading sessions";
pub const NO_SESSIONS: &str = "No sessions yet";
pub const NO_MATCHES: &str = "No sessions match";
pub const CLEAR_SEARCH: &str = "Clear search";
pub const RETRY_SESSIONS: &str = "Reload sessions";
pub const SESSIONS_FAILED: &str = "Sessions did not load";
pub const OPEN_PALETTE: &str = "Command palette";

#[must_use]
pub fn sessions_failed(cause: &str) -> String {
    format!("{SESSIONS_FAILED}: {cause}")
}

pub const SESSION_HEADER: &str = "Session header";
pub const LOADING_SESSION: &str = "Loading session";
pub const MISSING: &str = "Session not found";
pub const RETRYING: &str = "Retrying";
pub const FAILED: &str = "Last run failed";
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
pub const NOT_CONNECTED: &str = "Shows once this app is connected to an instance.";
pub const NO_HARNESS: &str =
    "This instance does not serve this app; an administrator can enable it.";
pub const NO_EXTENSION: &str = "This instance does not offer it; an administrator can enable it.";
pub const NOT_GRANTED: &str = "Your account may not open it here; ask an administrator.";
pub const TURNED_OFF: &str = "Turned off on this instance; an administrator can turn it on.";
pub const ACCOUNT: &str = "Account and instance";
pub const CLOSE_SIDEBAR: &str = "Close sidebar";
pub const SEARCH: &str = "Search";
pub const READING: &str = "Conversation";
pub const COMPOSER: &str = "Composer";
pub const HOME: &str = "Home";
pub const APP_MENU: &str = "Menu";
pub const TABS: &str = "Open sessions";
pub const CLOSE_TAB: &str = "Close tab";
pub const CMD_HOME: &str = "Home";
pub const CMD_SELECT_TAB: &str = "Open the focused tab";
pub const CMD_CLOSE_TAB: &str = "Close the open tab";
pub const CMD_NEXT_TAB: &str = "Next tab";
pub const CMD_PREVIOUS_TAB: &str = "Previous tab";
pub const CMD_GO_INBOX: &str = "Inbox";
pub const CMD_GO_DRIVE: &str = "Drive";
pub const CMD_GO_BRAIN: &str = "Brain";
pub const CMD_GO_GOVERNANCE: &str = "Governance";
pub const CMD_GO_SETTINGS: &str = "Settings";
pub const ACCOUNT_MENU: &str = "Account";
pub const MENU_SETTINGS: &str = "Settings";
pub const MENU_SWITCH_INSTANCE: &str = "Switch instance";
pub const MENU_SIGN_OUT: &str = "Sign out";
pub const FACT_PROJECT: &str = "Project";
pub const FACT_MODEL: &str = "Model";
pub const FACT_MODE: &str = "Mode";
pub const FACT_TOKENS: &str = "Tokens";
pub const FACT_COST: &str = "Cost";
pub const FACT_GOVERNANCE: &str = "Governance";
pub const FACT_TODOS: &str = "Todos";
pub const NO_TODOS: &str = "No todos in this session";
pub const SESSION_MENU: &str = "Session actions";
pub const MENU_COMPACT: &str = "Compact";
pub const MENU_DELETE: &str = "Delete";
pub const MENU_CLOSE: &str = "Close";
pub const MENU_CLOSE_OTHERS: &str = "Close others";
pub const CANCEL: &str = "Cancel";
pub const DELETE_SESSION_BODY: &str =
    "Its messages are deleted from this device. This cannot be undone.";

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
pub const fn empty(list: EmptyList) -> &'static str {
    match list {
        EmptyList::Loading => LOADING_SESSIONS,
        EmptyList::NoSessions => NO_SESSIONS,
        EmptyList::NoMatches => NO_MATCHES,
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
pub fn sync(line: SyncLine) -> String {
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
pub fn sync_short(line: SyncLine) -> String {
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
pub const fn fix(fix: Fix) -> &'static str {
    match fix {
        Fix::SyncNow | Fix::Wait => "Retry",
        Fix::SignIn => "Sign in",
        Fix::ReviewKey => "Review key",
        Fix::AskAdministrator => "Details",
    }
}

#[must_use]
pub fn delete_session(title: &str) -> String {
    format!("Delete “{title}”?")
}

#[must_use]
pub fn todo_progress(done: usize, total: usize) -> String {
    format!("{done} of {total}")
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
pub fn changes(files_changed: u64, added_lines: u64, removed_lines: u64) -> String {
    format!(
        "Changes: {}, {} {}",
        files(files_changed),
        added(added_lines),
        removed(removed_lines)
    )
}

#[must_use]
pub fn count(label: &str, n: u64) -> String {
    format!("{label}, {n}")
}

// Why: a token figure grouped in thousands, so a long run reads at a glance.
#[must_use]
pub fn tokens(n: u64) -> String {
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
pub fn cost(microdollars: i64) -> String {
    let sign = if microdollars < 0 { "-" } else { "" };
    let n = microdollars.unsigned_abs();
    format!("{sign}${}.{:04}", n / 1_000_000, (n % 1_000_000) / 100)
}

#[must_use]
pub fn files(n: u64) -> String {
    if n == 1 {
        "1 file".to_owned()
    } else {
        format!("{n} files")
    }
}
