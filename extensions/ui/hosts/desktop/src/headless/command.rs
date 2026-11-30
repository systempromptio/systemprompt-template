//! The `run` and `login` subcommands: core's headless entry over this
//! host's identity and the live app's data root, the process's standard
//! streams, Ctrl-C as cancellation, and the command's exit status as the
//! process's (a usage error is 64). No window, no Rune `App`, no single
//! instance: a command runs beside an open window.
//!
//! The composition matches the live app's (`live/services.rs`): the same
//! data root and file names (core's `DataRoot` keeps `data/sessions.db` and
//! `state/accounts.json`, as `LivePaths` does), the same sealer, and
//! governance as the one extension, since the window links no other.

use std::ffi::OsString;
use std::io::BufReader;
use std::sync::Arc;
use std::time::Duration;

use systemprompt_harness::command::{ExitStatus, HeadlessHost, MemorySettings, Streams};
use systemprompt_harness::extension::{HostInfo, SettingsAccess, SpExtensionRegistration};
use systemprompt_harness::governance::GovernanceExtension;
use systemprompt_harness_brand::Identity;
use systemprompt_traits::CancellationToken;

use crate::live::paths::LivePaths;
use crate::platform;

const RUNTIME_THREAD: &str = "harness-runtime";
const RUNTIME_DRAIN: Duration = Duration::from_secs(2);

/// The host a command runs as, over the live app's paths.
#[must_use]
pub fn host(
    identity: &'static Identity,
    paths: &LivePaths,
    search_path: Option<OsString>,
    path_ext: Option<OsString>,
) -> HeadlessHost {
    // Why: the window keeps no extension preferences of its own yet, so a
    // command holds them in memory for its life, as core's headless store does.
    let settings: Arc<dyn SettingsAccess> = Arc::new(MemorySettings::default());
    HeadlessHost {
        info: HostInfo {
            product: identity.product(),
            display_name: identity.display_name(),
            version: identity.version(),
        },
        project_dir: identity.config_dir_name().to_owned(),
        device_name: identity.device_label(&systemprompt_device::accounts::computer_name()),
        data_root: paths.root.clone(),
        home: paths.home.clone(),
        documents: dirs::document_dir(),
        sealer: systemprompt_device::secure::platform_sealer(identity.app_id()),
        settings,
        registrations: vec![SpExtensionRegistration::of::<GovernanceExtension>(GovernanceExtension::ID)],
        verdicts_enabled: true,
        search_path,
        path_ext,
    }
}

/// The live app's paths for this build, as `live::launch::open` makes them.
#[must_use]
pub fn live_paths(identity: &Identity) -> LivePaths {
    let home = dirs::home_dir().unwrap_or_else(|| identity.data_root());
    LivePaths::under(identity.data_root(), home)
}

/// Runs one subcommand (`args` starts with its name) to its end.
#[must_use]
pub fn execute(args: Vec<String>) -> ExitStatus {
    let identity = systemprompt_harness_brand::identity();
    let _session = platform::before_command(identity);
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name(RUNTIME_THREAD)
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("harness: the async runtime did not start: {error}");
            return ExitStatus::Internal;
        },
    };
    let host = host(
        identity,
        &live_paths(identity),
        std::env::var_os("PATH"),
        std::env::var_os("PATHEXT"),
    );
    let cancel = CancellationToken::new();
    let interrupted = cancel.clone();
    runtime.spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            tracing::info!("interrupted");
            interrupted.cancel();
        }
    });
    let streams = Streams {
        input: BufReader::new(std::io::stdin()),
        output: std::io::stdout(),
        errors: std::io::stderr(),
    };
    let status = runtime.block_on(systemprompt_harness::command::execute(&host, args, streams, &cancel));
    tracing::info!(?status, "command finished");
    runtime.shutdown_timeout(RUNTIME_DRAIN);
    status
}

#[cfg(test)]
#[path = "command_tests.rs"]
mod tests;
