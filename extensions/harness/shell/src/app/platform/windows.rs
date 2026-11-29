//! Windows: the per-user installer writes the scheme's `HKCU\Software\Classes`
//! key pointing at the installed executable
//! (`packaging/harness/windows/harness.nsi`), and its uninstaller removes it,
//! so the running app registers nothing.
//!
//! Closing the last window ends the app. The application menu is not shown,
//! so no key is bound for it.

use systemprompt_harness_brand::Identity;
use systemprompt_traits::BackgroundTasks;

pub(crate) const QUITS_WITH_LAST_WINDOW: bool = true;
pub(crate) const BINDS_MENU_KEYS: bool = false;

pub(crate) fn register_link_handler(identity: &'static Identity, _tasks: &BackgroundTasks) {
    tracing::debug!(
        scheme = identity.scheme(),
        "the installer registers the URL scheme"
    );
}
