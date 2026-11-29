//! macOS: the bundle declares the scheme in `CFBundleURLTypes`
//! (`packaging/harness/macos/bundle.sh`) and LaunchServices registers it when
//! the bundle is installed, so the running app registers nothing.
//!
//! The app keeps running with no window open, as macOS apps do: the dock icon,
//! a link or the Window menu brings the main window back.
//!
//! The menu bar is the system menu bar, so its standard keys (Cmd-Q, Cmd-H,
//! Cmd-M) are bound.

use systemprompt_harness_brand::Identity;
use systemprompt_traits::BackgroundTasks;

pub(crate) const QUITS_WITH_LAST_WINDOW: bool = false;
pub(crate) const BINDS_MENU_KEYS: bool = true;

pub(crate) fn register_link_handler(identity: &'static Identity, _tasks: &BackgroundTasks) {
    tracing::debug!(
        scheme = identity.scheme(),
        "the bundle declares the URL scheme"
    );
}
