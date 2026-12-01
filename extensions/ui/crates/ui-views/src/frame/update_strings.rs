//! The words of the desktop update: the title bar's pill and its tooltip,
//! the status flyout's two sections, the command table's names, the toasts
//! a manual check raises and the What's New dialog.

pub const CMD_CHECK: &str = "Check for updates";
pub const CMD_DOWNLOAD: &str = "Download update";
pub const CMD_CANCEL: &str = "Cancel update download";
pub const CMD_RESTART: &str = "Restart to update";
pub const CMD_LATER: &str = "Update later";
pub const CMD_NOTES: &str = "Release notes";
pub const GROUP_UPDATES: &str = "Updates";

pub const PILL: &str = "Update";
pub const FLYOUT: &str = "Sync and updates";
pub const SYNC_HEADING: &str = "Sync";
pub const UPDATE_HEADING: &str = "Updates";
pub const CHECK_NOW: &str = "Check now";
pub const CHECKING: &str = "Checking for updates";
pub const UP_TO_DATE: &str = "Up to date";
pub const DOWNLOAD: &str = "Download";
pub const CANCEL: &str = "Cancel";
pub const RESTART: &str = "Restart to update";
pub const LATER: &str = "Later";
pub const NOTES: &str = "Release notes";
pub const TRY_AGAIN: &str = "Try again";
pub const UNAVAILABLE: &str = "Updates unavailable";

pub const WHATS_NEW_DONE: &str = "Done";
pub const WHATS_NEW_MUTE: &str = "Don't show these again";

#[must_use]
pub fn current(version: &str) -> String {
    format!("Version {version}")
}

#[must_use]
pub fn available(version: &str) -> String {
    format!("Version {version} is available")
}

#[must_use]
pub fn downloading(version: &str) -> String {
    format!("Downloading {version}")
}

#[must_use]
pub fn ready(version: &str) -> String {
    format!("Version {version} is ready")
}

#[must_use]
pub fn installing(version: &str) -> String {
    format!("Installing {version}")
}

#[must_use]
pub fn percent(percent: u8) -> String {
    format!("{percent}%")
}

// Why: the bar's words beside the percent, in whole megabytes once the
// file is that large and in kilobytes below it.
#[must_use]
pub fn bytes(received: u64, total: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * KB;
    if total >= MB {
        format!("{} of {} MB", received / MB, total.div_ceil(MB))
    } else {
        format!("{} of {} KB", received / KB, total.div_ceil(KB))
    }
}

#[must_use]
pub fn downloading_tip(version: &str, percent: u8) -> String {
    format!("Downloading {version}: {percent}%")
}

#[must_use]
pub fn whats_new(version: &str) -> String {
    format!("What's new in {version}")
}

pub const SETTINGS_VERSION: &str = "Version";
pub const SETTINGS_CHANNEL: &str = "Channel";
pub const AUTO_DOWNLOAD: &str = "Download updates automatically";
pub const AUTO_DOWNLOAD_HELP: &str =
    "A new version downloads in the background; it installs when you restart.";
pub const RELEASE_NOTES: &str = "Show release notes after an update";
pub const RELEASE_NOTES_HELP: &str =
    "What changed, shown once on the first launch of a new version.";
pub const ACTION_CHECKING: &str = "Checking";
pub const ACTION_INSTALLING: &str = "Installing";
pub const NOT_UPDATING: &str = "This build does not update itself.";

// Why: the Settings button follows the phase, as OpenCode's does.
#[must_use]
pub fn action_downloading(percent: u8) -> String {
    format!("Downloading {percent}%")
}
