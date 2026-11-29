//! Linux: the app registers itself at each start of the primary instance.
//!
//! The app id and scheme are validated first; a value that fails aborts the
//! registration. When a system package already installs an entry with the
//! same file name under `XDG_DATA_DIRS`, no user entry or icon is written, so
//! the package's entry is not shadowed. Otherwise the entry and icon are
//! written under the XDG data directory, each only when its content differs.
//! The scheme is claimed only when `xdg-mime` names no handler; a handler
//! the user or another package chose is left in place.
//!
//! The external tools run with a time limit, after which they are killed. A
//! missing or failing tool is logged, not fatal: the entry alone still gives
//! the launcher and the window match.
//!
//! Closing the last window ends the app. The application menu is not shown,
//! so no key is bound for it.

use std::io::Read as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use systemprompt_harness_brand::Identity;
use systemprompt_traits::BackgroundTasks;

use crate::app::desktop_entry::{self, DesktopEntry, EntryError, HandlerDecision};
use crate::app::icon;

pub(crate) const QUITS_WITH_LAST_WINDOW: bool = true;
pub(crate) const BINDS_MENU_KEYS: bool = false;

const TASK: &str = "link-handler";
const PORTABLE_IMAGE: &str = "APPIMAGE";
const PORTABLE_IMAGE_DIR: &str = "APPDIR";
const SYSTEM_DATA_DIRS: &str = "XDG_DATA_DIRS";
const TOOL_TIMEOUT: Duration = Duration::from_secs(5);
const TOOL_POLL: Duration = Duration::from_millis(50);

pub(crate) fn register_link_handler(identity: &'static Identity, tasks: &BackgroundTasks) {
    tasks.spawn_blocking(TASK, move || {
        if let Err(error) = register(identity) {
            tracing::warn!(error = %error, "the URL scheme was not registered");
        }
    });
}

#[derive(Debug, thiserror::Error)]
enum RegisterError {
    #[error("no XDG data directory")]
    NoDataDir,
    #[error("the executable path could not be found: {0}")]
    Executable(std::io::Error),
    #[error(transparent)]
    Entry(#[from] EntryError),
}

fn register(identity: &Identity) -> Result<(), RegisterError> {
    let data_dir = dirs::data_dir().ok_or(RegisterError::NoDataDir)?;
    let current = std::env::current_exe().map_err(RegisterError::Executable)?;
    let image = std::env::var_os(PORTABLE_IMAGE);
    let image_dir = std::env::var_os(PORTABLE_IMAGE_DIR);
    let executable =
        desktop_entry::choose_executable(&current, image.as_deref(), image_dir.as_deref())?;
    let executable_text = executable
        .to_str()
        .ok_or_else(|| EntryError::NotUtf8(executable.clone()))?;
    let entry = DesktopEntry {
        name: identity.display_name(),
        app_id: identity.app_id(),
        scheme: identity.scheme(),
        executable: executable_text,
    };
    entry.validate()?;
    let system_dirs =
        desktop_entry::system_data_dirs(std::env::var_os(SYSTEM_DATA_DIRS).as_deref());
    match entry.system_entry(&data_dir, &system_dirs, Path::exists) {
        Some(system) => tracing::info!(
            entry = %system.display(),
            "a system package provides the desktop entry; no user entry is written"
        ),
        None => write_user_entry(&entry, &data_dir)?,
    }
    claim_scheme(&entry);
    Ok(())
}

fn write_user_entry(entry: &DesktopEntry<'_>, data_dir: &Path) -> Result<(), EntryError> {
    desktop_entry::write_if_changed(&entry.icon_path(data_dir), icon::PNG)?;
    let changed =
        desktop_entry::write_if_changed(&entry.entry_path(data_dir), entry.render().as_bytes())?;
    if changed {
        let applications = desktop_entry::applications_dir(data_dir);
        if let Some((status, _)) =
            bounded(desktop_entry::UPDATE_DATABASE, [applications.as_os_str()])
            && !status.success()
        {
            tracing::warn!(program = desktop_entry::UPDATE_DATABASE, status = %status, "the registration step failed");
        }
    }
    Ok(())
}

fn claim_scheme(entry: &DesktopEntry<'_>) {
    let query =
        bounded(desktop_entry::XDG_MIME, entry.query_arguments()).and_then(|(status, stdout)| {
            if status.success() {
                Some(String::from_utf8_lossy(&stdout).into_owned())
            } else {
                tracing::debug!(status = %status, "the handler query failed");
                None
            }
        });
    match entry.handler_decision(query.as_deref()) {
        HandlerDecision::Claim => match bounded(desktop_entry::XDG_MIME, entry.default_arguments())
        {
            Some((status, _)) if !status.success() => {
                tracing::warn!(program = desktop_entry::XDG_MIME, status = %status, "the registration step failed");
            },
            _ => {},
        },
        HandlerDecision::AlreadyHandler | HandlerDecision::Unknown => {},
        HandlerDecision::OtherHandler => tracing::info!(
            scheme = entry.scheme,
            "another application handles the URL scheme; it is left in place"
        ),
    }
}

// Why: Runs `program` with no input, waits at most [`TOOL_TIMEOUT`] and returns
// its exit status and standard output. `None` when it did not start or was
// killed at the time limit; each case is logged.
fn bounded<I, A>(program: &str, arguments: I) -> Option<(ExitStatus, Vec<u8>)>
where
    I: IntoIterator<Item = A>,
    A: AsRef<std::ffi::OsStr>,
{
    let mut child = match Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            tracing::warn!(program, error = %error, "the registration step did not run");
            return None;
        },
    };
    let deadline = Instant::now() + TOOL_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut stdout = Vec::new();
                if let Some(mut pipe) = child.stdout.take()
                    && let Err(error) = pipe.read_to_end(&mut stdout)
                {
                    tracing::debug!(program, error = %error, "the output was not read");
                }
                return Some((status, stdout));
            },
            Ok(None) if Instant::now() < deadline => std::thread::sleep(TOOL_POLL),
            Ok(None) => {
                if let Err(error) = child.kill().and_then(|()| child.wait().map(drop)) {
                    tracing::warn!(program, error = %error, "the timed-out step was not stopped");
                }
                tracing::warn!(program, timeout = ?TOOL_TIMEOUT, "the registration step timed out and was killed");
                return None;
            },
            Err(error) => {
                tracing::warn!(program, error = %error, "the registration step was lost");
                return None;
            },
        }
    }
}
