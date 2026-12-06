//! The `run` and `login` subcommands:
//!
//! core's headless entry over this host's identity and the live app's data
//! root, the process's standard streams, Ctrl-C as cancellation, and the
//! command's exit status as the process's (a usage error is 64).
//!
//! No window, no Rune `App`, no single instance: a command runs beside an open
//! window.
//!
//! The composition matches the live app's (`live/services.rs`): the same
//! data root and file names (core's `DataRoot` keeps `data/sessions.db` and
//! `state/accounts.json`, as `LivePaths` does), the same sealer, host id,
//! layout (`live::product`) and routines configuration
//! (`RoutinesConfig::dynwork`), and the same
//! extensions the window links (`live::services::WIRED`).

use std::ffi::OsString;
use std::io::BufReader;
use std::sync::Arc;
use std::time::Duration;

use systemprompt_device_members::routines::config::RoutinesConfig;
use systemprompt_harness::command::{ExitStatus, HeadlessHost, MemorySettings, Streams};
use systemprompt_harness::contract::Dependencies;
use systemprompt_harness::extension::{HostInfo, SettingsAccess};
use systemprompt_harness_brand::Identity;
use systemprompt_traits::{CancellationToken, OwnedTask};

use crate::live::paths::LivePaths;
use crate::live::product;
use crate::live::services::WIRED;
use crate::platform;

const RUNTIME_THREAD: &str = "harness-runtime";
const RUNTIME_DRAIN: Duration = Duration::from_secs(2);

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
        host: product::host(),
        info: HostInfo {
            product: identity.product(),
            display_name: identity.display_name(),
            version: identity.version(),
        },
        layout: product::layout(identity),
        seeds: Dependencies::new().with(RoutinesConfig::dynwork()),
        device_name: identity.device_label(&systemprompt_device::accounts::computer_name()),
        data_root: paths.root.clone(),
        home: paths.home.clone(),
        documents: dirs::document_dir(),
        sealer: systemprompt_device::secure::platform_sealer(identity.app_id()),
        settings,
        registrations: WIRED.to_vec(),
        verdicts_enabled: true,
        search_path,
        path_ext,
    }
}

#[must_use]
pub fn live_paths(identity: &Identity) -> LivePaths {
    let home = dirs::home_dir().unwrap_or_else(|| identity.data_root());
    LivePaths::under(identity.data_root(), home)
}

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
            // Why: `before_command` tees warnings and errors to standard error,
            // so this reaches the terminal as well as the log.
            tracing::error!(%error, "the async runtime did not start");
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
    let interrupt = {
        let _entered = runtime.enter();
        OwnedTask::spawn("interrupt", async move {
            match tokio::signal::ctrl_c().await {
                Ok(()) => {
                    tracing::info!("interrupted");
                    interrupted.cancel();
                },
                Err(error) => tracing::warn!(%error, "an interrupt cannot be heard"),
            }
        })
    };
    let streams = Streams {
        input: BufReader::new(std::io::stdin()),
        output: std::io::stdout(),
        errors: std::io::stderr(),
    };
    let status = runtime.block_on(systemprompt_harness::command::execute(
        &host, args, streams, &cancel,
    ));
    tracing::info!(?status, "command finished");
    interrupt.abort();
    runtime.shutdown_timeout(RUNTIME_DRAIN);
    status
}

#[cfg(test)]
#[path = "command_tests.rs"]
mod tests;
