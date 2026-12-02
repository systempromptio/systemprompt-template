//! The host's log: a daily rolling file in the system's log place for this
//! app, kept for a week, with warnings and errors also on standard error.
//! No log file is not a reason to refuse to start: the window still opens and
//! standard error still carries what matters. `HARNESS_LOG=debug` (or
//! `trace`) makes a release build as talkative as a debug one, for a fault
//! that only shows on a person's machine.

use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt::writer::MakeWriterExt as _;

use super::Identity;

pub(super) type Guard = tracing_appender::non_blocking::WorkerGuard;

const SUFFIX: &str = "log";
const KEEP_FILES: usize = 7;

#[expect(
    clippy::print_stderr,
    reason = "no log subscriber exists yet, so standard error is the only sink"
)]
pub(super) fn init(identity: &Identity, directory: Option<std::path::PathBuf>) -> Option<Guard> {
    let level = match std::env::var("HARNESS_LOG").ok().as_deref().map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("trace") => tracing::Level::TRACE,
        Some(v) if v.eq_ignore_ascii_case("debug") => tracing::Level::DEBUG,
        _ if cfg!(debug_assertions) => tracing::Level::DEBUG,
        _ => tracing::Level::INFO,
    };
    let stderr = std::io::stderr.with_max_level(tracing::Level::WARN);
    let appender = directory
        .or_else(|| super::os::log_dir(identity))
        .and_then(|directory| {
            // Why: the appender prunes old files as it is built and reports a
            // missing directory on standard error, which a first launch always
            // has; the directory is made first.
            if let Err(error) = std::fs::create_dir_all(&directory) {
                eprintln!("harness: no log directory {}: {error}", directory.display());
                return None;
            }
            RollingFileAppender::builder()
                .rotation(Rotation::DAILY)
                .filename_prefix(identity.scheme())
                .filename_suffix(SUFFIX)
                .max_log_files(KEEP_FILES)
                .build(&directory)
                .inspect_err(|error| {
                    eprintln!("harness: no log file in {}: {error}", directory.display());
                })
                .ok()
        });
    let Some(appender) = appender else {
        install(
            tracing_subscriber::fmt()
                .with_writer(stderr)
                .with_max_level(level)
                .try_init(),
        );
        return None;
    };
    let (file, guard) = tracing_appender::non_blocking(appender);
    install(
        tracing_subscriber::fmt()
            .with_writer(file.and(stderr))
            .with_max_level(level)
            .with_ansi(false)
            .with_target(true)
            .try_init(),
    );
    Some(guard)
}

#[expect(
    clippy::print_stderr,
    reason = "no log subscriber of ours exists, so standard error is the only sink"
)]
fn install(result: Result<(), Box<dyn std::error::Error + Send + Sync>>) {
    if let Err(error) = result {
        eprintln!("harness: a log subscriber was already installed: {error}");
    }
}
