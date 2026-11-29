//! Windows: the per-user installer writes the scheme's `HKCU\Software\Classes`
//! key pointing at the installed executable
//! (`packaging/harness/windows/harness.nsi`), and its uninstaller removes it,
//! so the running app registers nothing.

use systemprompt_harness_brand::Identity;
use systemprompt_traits::BackgroundTasks;

pub(crate) fn register_link_handler(identity: &'static Identity, _tasks: &BackgroundTasks) {
    tracing::debug!(
        scheme = identity.scheme(),
        "the installer registers the URL scheme"
    );
}
