//! Linux: the app registers itself at each start of the primary instance. It
//! writes its desktop entry and icon under the XDG data directory and, when
//! `xdg-mime` names another handler for its scheme, makes itself the handler.
//! A file is rewritten only when its content differs, and a missing
//! `xdg-mime` or `update-desktop-database` is logged, not fatal: the entry
//! alone still gives the launcher and the window match.
//!
//! The executable named in the entry is the portable image's own path when
//! the app runs from one (`APPIMAGE`), otherwise the running executable.

use std::path::{Path, PathBuf};
use std::process::Command;

use systemprompt_harness_brand::Identity;
use systemprompt_traits::BackgroundTasks;

use crate::app::desktop_entry::{self, DesktopEntry};
use crate::app::icon;

const TASK: &str = "link-handler";
const PORTABLE_IMAGE: &str = "APPIMAGE";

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
    #[error("the executable path {0} is not UTF-8")]
    NotUtf8(PathBuf),
    #[error("writing {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
}

fn register(identity: &Identity) -> Result<(), RegisterError> {
    let data_dir = dirs::data_dir().ok_or(RegisterError::NoDataDir)?;
    let executable = executable()?;
    let executable = executable
        .to_str()
        .ok_or_else(|| RegisterError::NotUtf8(executable.clone()))?;
    let entry = DesktopEntry {
        name: identity.display_name(),
        app_id: identity.app_id(),
        scheme: identity.scheme(),
        executable,
    };
    write_if_changed(&entry.icon_path(&data_dir), icon::PNG)?;
    let entry_changed = write_if_changed(&entry.entry_path(&data_dir), entry.render().as_bytes())?;
    if entry_changed {
        let applications = desktop_entry::applications_dir(&data_dir);
        run(desktop_entry::UPDATE_DATABASE, [applications.as_os_str()]);
    }
    let current = output(desktop_entry::XDG_MIME, entry.query_arguments());
    if !current
        .as_deref()
        .is_some_and(|current| entry.is_handler(current))
    {
        run(desktop_entry::XDG_MIME, entry.default_arguments());
    }
    Ok(())
}

fn executable() -> Result<PathBuf, RegisterError> {
    match std::env::var_os(PORTABLE_IMAGE) {
        Some(image) if !image.is_empty() => Ok(PathBuf::from(image)),
        _ => std::env::current_exe().map_err(RegisterError::Executable),
    }
}

fn write_if_changed(path: &Path, content: &[u8]) -> Result<bool, RegisterError> {
    if std::fs::read(path).is_ok_and(|existing| existing == content) {
        return Ok(false);
    }
    let failed = |source| RegisterError::Write {
        path: path.to_path_buf(),
        source,
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    std::fs::write(path, content).map_err(failed)?;
    Ok(true)
}

fn output<I, A>(program: &str, arguments: I) -> Option<String>
where
    I: IntoIterator<Item = A>,
    A: AsRef<std::ffi::OsStr>,
{
    match Command::new(program).args(arguments).output() {
        Ok(output) if output.status.success() => {
            Some(String::from_utf8_lossy(&output.stdout).into_owned())
        },
        Ok(output) => {
            tracing::debug!(program, status = %output.status, "the query named no handler");
            None
        },
        Err(error) => {
            tracing::debug!(program, error = %error, "the query did not run");
            None
        },
    }
}

fn run<I, A>(program: &str, arguments: I)
where
    I: IntoIterator<Item = A>,
    A: AsRef<std::ffi::OsStr>,
{
    match Command::new(program).args(arguments).status() {
        Ok(status) if status.success() => {},
        Ok(status) => tracing::warn!(program, status = %status, "the registration step failed"),
        Err(error) => tracing::warn!(program, error = %error, "the registration step did not run"),
    }
}
