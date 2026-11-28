//! macOS: the bundle declares the scheme in `CFBundleURLTypes`
//! (`packaging/harness/macos/bundle.sh`) and LaunchServices registers it when
//! the bundle is installed, so the running app registers nothing.

use systemprompt_harness_brand::Identity;
use systemprompt_traits::BackgroundTasks;

pub(crate) fn register_link_handler(identity: &'static Identity, _tasks: &BackgroundTasks) {
    tracing::debug!(
        scheme = identity.scheme(),
        "the bundle declares the URL scheme"
    );
}
