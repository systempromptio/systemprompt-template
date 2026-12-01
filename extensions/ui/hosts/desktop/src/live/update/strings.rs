//! The host's words for the update: why a build does not update itself,
//! the toasts a launch after an update and a manual check raise, and the
//! causes an installer's result names.

pub const OFF_DEBUG: &str = "This is a development build; it does not update itself.";
pub const OFF_UNPACKAGED: &str =
    "This copy was not installed from a package, so it does not update itself.";
pub const OFF_UNSUPPORTED: &str = "No updates are published for this platform.";
pub const OFF_SIGNED_OUT: &str = "Sign in to an instance to receive updates.";
pub const OFF_NOT_PUBLISHED: &str = "Your instance does not publish updates for this app.";
pub const OFF_TURNED_OFF: &str = "Updates are turned off for this copy.";

pub const UP_TO_DATE: &str = "You're up to date";
pub const RESTART: &str = "Restart";
pub const DOWNLOAD: &str = "Download";
pub const TRY_AGAIN: &str = "Try again";
pub const CHECK_FAILED: &str = "The update check did not finish";
pub const DOWNLOAD_FAILED: &str = "The update did not download";
pub const INSTALL_FAILED: &str = "The update was not installed";

pub const RESULT_FAILED: &str =
    "The installer could not finish. Download the latest version from your administrator and run the installer.";
pub const RESULT_RUNNING: &str =
    "The app was still running when the installer tried to replace it. Try the update again.";

#[must_use]
pub fn current(version: &str) -> String {
    format!("Version {version} of this app is current.")
}

#[must_use]
pub fn ready(version: &str) -> String {
    format!("Version {version} is ready")
}

#[must_use]
pub fn available(version: &str) -> String {
    format!("Version {version} is available")
}

#[must_use]
pub fn updated(version: &str) -> String {
    format!("Updated to {version}")
}
