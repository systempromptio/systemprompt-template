//! The host's words for the update: why a build does not update itself and
//! the causes an installer's result names. The toasts' words are the host
//! catalogue's (`HostWords`).

pub const OFF_DEBUG: &str = "This is a development build; it does not update itself.";
pub const OFF_UNPACKAGED: &str =
    "This copy was not installed from a package, so it does not update itself.";
pub const OFF_UNSUPPORTED: &str = "No updates are published for this platform.";
pub const OFF_SIGNED_OUT: &str = "Sign in to an instance to receive updates.";
pub const OFF_NOT_PUBLISHED: &str = "Your instance does not publish updates for this app.";
pub const OFF_TURNED_OFF: &str = "Updates are turned off for this copy.";

pub const RESULT_FAILED: &str = "The installer could not finish. Download the latest version from your administrator and run the installer.";
pub const RESULT_RUNNING: &str =
    "The app was still running when the installer tried to replace it. Try the update again.";
