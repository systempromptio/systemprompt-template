//! The native shell: reads the launch, becomes (or hands
//! off to) the running instance, starts the services on one tokio runtime,
//! opens the window and shuts everything down when the app quits.
//!
//! The `harness` binary calls [`run`]; the modules are public so the test
//! workspace reaches what it tests.

pub mod app;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use anyhow::Context as _;
use tokio::runtime::Runtime;

use crate::app::headless::Environment;
use crate::app::single_instance::{self, Instance};
use crate::app::window::{self, Launch};
use systemprompt_harness_views::app::deeplink::{self, LaunchRequest};
use systemprompt_harness_views::app::headless::{self as invocation, Invocation};
use systemprompt_harness_views::app::paths::{self, AppPaths, Forbidden};
use systemprompt_harness_views::app::settings_store::SettingsStore;
use systemprompt_harness_views::app::{Services, ServicesConfig};

use crate::app::{logging, version};

const SHUTDOWN_WAIT: Duration = Duration::from_secs(5);
const RUNTIME_DRAIN: Duration = Duration::from_secs(2);
const RUNTIME_THREAD: &str = "harness-runtime";

fn report(message: &str) {
    // Why: discard-ok: standard error is the last place left to report to.
    drop(writeln!(std::io::stderr(), "{message}"));
}

pub fn run() -> ExitCode {
    let arguments: Vec<String> = launch_arguments().collect();
    if version::requested(&arguments) {
        return version::print(systemprompt_harness_brand::identity());
    }
    if app::info_plist::requested(&arguments) {
        return app::info_plist::print(systemprompt_harness_brand::identity());
    }
    app::tls::install_crypto_provider();
    match start(arguments) {
        Ok(code) => code,
        Err(error) => {
            report(&format!("startup failed: {error:#}"));
            tracing::error!(error = ?error, "startup failed");
            ExitCode::FAILURE
        },
    }
}

fn start(arguments: Vec<String>) -> anyhow::Result<ExitCode> {
    let identity = systemprompt_harness_brand::identity();
    let home = dirs::home_dir().unwrap_or_else(|| identity.data_root());
    let paths = AppPaths {
        documents: dirs::document_dir(),
        ..AppPaths::under(identity.data_root(), home)
    };
    paths.ensure().context("creating the data directories")?;
    // Why: discard-ok: without a log file the failure has nowhere to go.
    let _log = logging::init(&paths.logs, identity.scheme()).ok();

    if let Invocation::Command(args) = invocation::invocation(arguments.clone()) {
        let runtime = build_runtime()?;
        let environment = Environment {
            search_path: std::env::var_os("PATH"),
            path_ext: std::env::var_os("PATHEXT"),
        };
        let code = app::headless::execute(&runtime, &paths, args, environment);
        runtime.shutdown_timeout(RUNTIME_DRAIN);
        return Ok(code);
    }

    let handed_on = arguments.clone();
    let mut request = deeplink::parse_args(identity.scheme(), arguments).unwrap_or_else(|error| {
        tracing::warn!(error = %error, "command line not understood");
        LaunchRequest::default()
    });
    request.directory = request.directory.as_deref().and_then(paths::absolute);

    let runtime = build_runtime()?;
    let instance =
        match runtime.block_on(single_instance::acquire(&identity.data_root(), handed_on)) {
            Ok(instance) => instance,
            Err(error) => {
                let refusal = single_instance::refusal(&error);
                report(&refusal.message);
                tracing::error!(error = ?error, "{}", refusal.message);
                window::show_fatal();
                return Ok(ExitCode::from(refusal.status));
            },
        };
    if matches!(instance, Instance::Forwarded) {
        tracing::info!("handed the start to the running app");
        return Ok(ExitCode::SUCCESS);
    }

    let settings = SettingsStore::load(paths.ui_settings_file());
    let directory = launch_directory(&request, &paths, &settings);
    let config = ServicesConfig {
        identity,
        paths,
        runtime: runtime.handle().clone(),
        settings,
        search_path: std::env::var_os("PATH"),
        path_ext: std::env::var_os("PATHEXT"),
    };
    let services = match Services::start(config) {
        Ok(services) => services,
        Err(error) => {
            tracing::error!(error = ?error, "services did not start");
            window::show_fatal();
            return Ok(ExitCode::FAILURE);
        },
    };

    let (sender, requests) = tokio::sync::mpsc::unbounded_channel();
    if let Instance::Primary(guard) = instance {
        let _entered = runtime.enter();
        single_instance::serve(guard, identity.scheme(), services.tasks(), sender.clone());
        app::platform::register_link_handler(identity, services.tasks());
    }
    window::run(Launch {
        services: services.clone(),
        directory,
        links: request.links,
        forward: sender,
        requests,
    });
    stop(&runtime, &services);
    runtime.shutdown_timeout(RUNTIME_DRAIN);
    Ok(ExitCode::SUCCESS)
}

fn build_runtime() -> anyhow::Result<Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name(RUNTIME_THREAD)
        .build()
        .context("starting the async runtime")
}

fn launch_arguments() -> impl Iterator<Item = String> {
    std::env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
}

fn launch_directory(
    request: &LaunchRequest,
    paths: &AppPaths,
    settings: &SettingsStore,
) -> PathBuf {
    let forbidden = Forbidden {
        system_root: std::env::var_os("SystemRoot").map(PathBuf::from),
        install_dir: std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_path_buf)),
    };
    let scheme = systemprompt_harness_brand::identity().scheme();
    let requested = request
        .project_directory(scheme)
        .and_then(|directory| paths::absolute(&directory));
    let last = settings.get().last_project;
    paths::choose_directory(requested, last, &paths.home, &forbidden, Path::is_dir)
}

fn stop(runtime: &Runtime, services: &Services) {
    let services = services.clone();
    let finished = runtime
        .block_on(async move { tokio::time::timeout(SHUTDOWN_WAIT, services.shutdown()).await });
    if finished.is_err() {
        tracing::warn!("shutdown did not finish in time");
    }
}
