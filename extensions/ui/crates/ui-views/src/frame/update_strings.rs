//! The words of the desktop update: the title bar's pill and its tooltip,
//! the status flyout's two sections, the command table's names, the toasts
//! a manual check raises and the What's New dialog.

pub(crate) const CMD_CHECK: &str = "Check for updates";
pub(crate) const CMD_DOWNLOAD: &str = "Download update";
pub(crate) const CMD_CANCEL: &str = "Cancel update download";
pub(crate) const CMD_RESTART: &str = "Restart to update";
pub(crate) const CMD_LATER: &str = "Update later";
pub(crate) const CMD_NOTES: &str = "Release notes";
pub(crate) const GROUP_UPDATES: &str = "Updates";

pub(crate) const PILL: &str = "Update";
pub(crate) const FLYOUT: &str = "Sync and updates";
pub(crate) const SYNC_HEADING: &str = "Sync";
pub(crate) const UPDATE_HEADING: &str = "Updates";
pub(crate) const CHECK_NOW: &str = "Check now";
pub(crate) const CHECKING: &str = "Checking for updates";
pub(crate) const UP_TO_DATE: &str = "Up to date";
pub(crate) const DOWNLOAD: &str = "Download";
pub(crate) const CANCEL: &str = "Cancel";
pub(crate) const RESTART: &str = "Restart to update";
pub(crate) const LATER: &str = "Later";
pub(crate) const NOTES: &str = "Release notes";
pub(crate) const TRY_AGAIN: &str = "Try again";
pub(crate) const UNAVAILABLE: &str = "Updates unavailable";

pub(crate) const WHATS_NEW_DONE: &str = "Done";
pub(crate) const WHATS_NEW_MUTE: &str = "Don't show these again";

#[must_use]
pub(crate) fn current(version: &str) -> String {
    format!("Version {version}")
}

#[must_use]
pub(crate) fn available(version: &str) -> String {
    format!("Version {version} is available")
}

#[must_use]
pub(crate) fn downloading(version: &str) -> String {
    format!("Downloading {version}")
}

#[must_use]
pub(crate) fn ready(version: &str) -> String {
    format!("Version {version} is ready")
}

#[must_use]
pub(crate) fn installing(version: &str) -> String {
    format!("Installing {version}")
}

#[must_use]
pub(crate) fn percent(percent: u8) -> String {
    format!("{percent}%")
}

// Why: the bar's words beside the percent, in whole megabytes once the
// file is that large and in kilobytes below it.
#[must_use]
pub(crate) fn bytes(received: u64, total: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * KB;
    if total >= MB {
        format!("{} of {} MB", received / MB, total.div_ceil(MB))
    } else {
        format!("{} of {} KB", received / KB, total.div_ceil(KB))
    }
}

#[must_use]
pub(crate) fn downloading_tip(version: &str, percent: u8) -> String {
    format!("Downloading {version}: {percent}%")
}

#[must_use]
pub(crate) fn whats_new(version: &str) -> String {
    format!("What's new in {version}")
}

pub(crate) const SETTINGS_VERSION: &str = "Version";
pub(crate) const SETTINGS_CHANNEL: &str = "Channel";
pub(crate) const AUTO_DOWNLOAD: &str = "Download updates automatically";
pub(crate) const AUTO_DOWNLOAD_HELP: &str =
    "A new version downloads in the background; it installs when you restart.";
pub(crate) const RELEASE_NOTES: &str = "Show release notes after an update";
pub(crate) const RELEASE_NOTES_HELP: &str =
    "What changed, shown once on the first launch of a new version.";
pub(crate) const ACTION_CHECKING: &str = "Checking";
pub(crate) const ACTION_INSTALLING: &str = "Installing";
pub(crate) const NOT_UPDATING: &str = "This build does not update itself.";

// Why: the Settings button follows the phase, as OpenCode's does.
#[must_use]
pub(crate) fn action_downloading(percent: u8) -> String {
    format!("Downloading {percent}%")
}
