//! Linux: the window carries the icon itself (`_NET_WM_ICON` on X11,
//! `xdg-toplevel-icon-v1` where the Wayland compositor has it), and a desktop
//! entry named by the app id gives the launcher, the dock and the switcher
//! the name and icon everywhere else (GNOME matches a Wayland window to its
//! entry by app id). A system package that installs the entry wins: then no
//! user entry or icon is written. The link scheme is claimed only when no
//! other application handles it. The entry's text and rules are
//! `desktop_entry.rs`.

use std::path::PathBuf;
use std::process::Command;

use systemprompt_ui_views::components::theme::rune::{App, Cx, MenuItem, Titlebar};

use super::desktop_entry::{self, DesktopEntry, EntryError, HandlerDecision, XDG_MIME};
use super::{Identity, icon};
use crate::owned_thread::OwnedThread;

pub(super) const fn icon_resource() {}

// Why: Registration reads and writes files and may start `xdg-mime`, so it runs
// beside the launch instead of in front of the first frame.
pub(super) fn before_window(identity: &'static Identity) -> Option<OwnedThread> {
    let spawned = OwnedThread::spawn("harness-desktop-entry", move |_| {
        if let Err(error) = register(identity) {
            tracing::warn!(%error, "the desktop entry was not written");
        }
    });
    match spawned {
        Ok(thread) => Some(thread),
        Err(error) => {
            tracing::warn!(%error, "the desktop entry thread did not start");
            None
        },
    }
}

// Why: The native frame, or with the view's own bar Rune draws the desktop's
// caption buttons where the compositor draws no frame (GNOME).
pub(super) fn window<S: 'static>(app: App<S>, titlebar: Option<f32>) -> App<S> {
    match titlebar {
        Some(height) => app.titlebar(Titlebar::new(height)),
        None => app,
    }
}

// Why: the material under the window is the backdrop the system accepted.
pub(super) fn material_live<S: 'static>(cx: &Cx<S>) -> bool {
    cx.window_backdrop().is_active()
}

// Why: only macOS has an app menu bar; here the app's commands are reached
// from the window's own chords and palette.
pub(super) fn menus<S: 'static>(app: App<S>, _items: Vec<MenuItem<S>>) -> App<S> {
    app
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
}

fn xdg(var: &str, fallback: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(fallback)))
}

pub(super) fn log_dir(identity: &Identity) -> Option<PathBuf> {
    xdg("XDG_STATE_HOME", ".local/state").map(|d| d.join(identity.app_id()).join("logs"))
}

pub(super) fn native_failure(title: &str, _text: &str) {
    tracing::debug!(
        title,
        "no system message box is used here; standard error and the log carry it"
    );
}

#[derive(Debug, thiserror::Error)]
enum RegisterError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Entry(#[from] EntryError),
    #[error("the executable path is not UTF-8")]
    NotUtf8,
    #[error("no XDG data directory")]
    NoDataDir,
}

fn register(identity: &Identity) -> Result<(), RegisterError> {
    let exe = std::env::current_exe()?;
    let exe = desktop_entry::choose_executable(
        &exe,
        std::env::var_os("APPIMAGE").as_deref(),
        std::env::var_os("APPDIR").as_deref(),
    )?;
    let exe = exe.to_str().ok_or(RegisterError::NotUtf8)?;
    let entry = DesktopEntry::of(identity, exe);
    entry.validate()?;
    let data = xdg("XDG_DATA_HOME", ".local/share").ok_or(RegisterError::NoDataDir)?;
    let dirs = desktop_entry::system_data_dirs(std::env::var_os("XDG_DATA_DIRS").as_deref());
    if let Some(system) = entry.system_entry(&data, &dirs, std::path::Path::exists) {
        tracing::info!(entry = %system.display(), "a system package provides the desktop entry");
        claim_scheme(&entry);
        return Ok(());
    }
    desktop_entry::write_if_changed(&entry.icon_path(&data), icon::PNG)?;
    desktop_entry::write_if_changed(&entry.entry_path(&data), entry.render().as_bytes())?;
    claim_scheme(&entry);
    Ok(())
}

// Why: a missing `xdg-mime` is logged, not fatal: the entry alone still gives
// the launcher and the window match.
fn claim_scheme(entry: &DesktopEntry<'_>) {
    let answer = match Command::new(XDG_MIME)
        .args(entry.query_arguments())
        .output()
    {
        Ok(out) if out.status.success() => Some(String::from_utf8_lossy(&out.stdout).into_owned()),
        Ok(_) => Some(String::new()),
        Err(error) => {
            tracing::warn!(%error, "xdg-mime did not run");
            None
        },
    };
    match entry.handler_decision(answer.as_deref()) {
        HandlerDecision::Claim => match Command::new(XDG_MIME)
            .args(entry.default_arguments())
            .status()
        {
            Ok(status) if status.success() => {},
            Ok(status) => tracing::warn!(%status, "xdg-mime did not take the link scheme"),
            Err(error) => tracing::warn!(%error, "xdg-mime did not run"),
        },
        HandlerDecision::OtherHandler => {
            tracing::info!("another application handles the link scheme");
        },
        HandlerDecision::AlreadyHandler | HandlerDecision::Unknown => {},
    }
}
