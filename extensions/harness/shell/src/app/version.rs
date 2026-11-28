//! The version request: `harness --version` or `harness -V` prints the
//! build's display name and version and exits, before any window opens or a
//! subcommand runs.
//!
//! On Windows a release build is a GUI-subsystem program: the line reaches a
//! pipe or a file the parent passes, not the console of an interactive shell
//! (see `headless`).

use std::io::Write as _;
use std::process::ExitCode;

use systemprompt_harness_brand::Identity;

pub const FLAGS: [&str; 2] = ["--version", "-V"];

/// Whether the first argument asks for the version.
#[must_use]
pub fn requested(args: &[String]) -> bool {
    args.first()
        .is_some_and(|first| FLAGS.contains(&first.as_str()))
}

/// The line a version request prints: the display name, then the version.
#[must_use]
pub fn line(identity: &Identity) -> String {
    format!("{} {}", identity.display_name(), identity.version())
}

pub(crate) fn print(identity: &Identity) -> ExitCode {
    let mut out = std::io::stdout().lock();
    match writeln!(out, "{}", line(identity)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
