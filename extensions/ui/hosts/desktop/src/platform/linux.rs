//! Linux: the window carries the icon itself (`_NET_WM_ICON` on X11,
//! `xdg-toplevel-icon-v1` where the Wayland compositor has it), and a desktop
//! entry named by the app id gives the launcher, the dock and the switcher
//! the name and icon everywhere else (GNOME matches a Wayland window to its
//! entry by app id). A system package that installs the entry wins: then no
//! user entry or icon is written. The link scheme is claimed only when no
//! other application handles it.

use std::path::{Path, PathBuf};
use std::process::Command;

use systemprompt_ui_views::components::theme::rune::{App, Titlebar};

use super::{Identity, icon};

const TEMPLATE: &str = include_str!("../../../../../../packaging/harness/linux/harness.desktop.in");
const XDG_MIME: &str = "xdg-mime";

pub(super) fn icon_resource() {}

/// Registration reads and writes files and may start `xdg-mime`, so it runs
/// beside the launch instead of in front of the first frame.
pub(super) fn before_window(identity: &'static Identity) {
    let spawned = std::thread::Builder::new()
        .name("harness-desktop-entry".into())
        .spawn(move || {
            if let Err(error) = register(identity) {
                tracing::warn!(%error, "the desktop entry was not written");
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "the desktop entry thread did not start");
    }
}

/// The native frame, or with the view's own bar Rune draws the desktop's
/// caption buttons where the compositor draws no frame (GNOME).
pub(super) fn window<S: 'static>(app: App<S>, titlebar: Option<f32>) -> App<S> {
    match titlebar {
        Some(height) => app.titlebar(Titlebar::new(height)),
        None => app,
    }
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from)
}

fn xdg(var: &str, fallback: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(fallback)))
}

/// `$XDG_STATE_HOME/<app id>/logs`.
pub(super) fn log_dir(identity: &Identity) -> Option<PathBuf> {
    xdg("XDG_STATE_HOME", ".local/state").map(|d| d.join(identity.app_id).join("logs"))
}

fn valid_id(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// A desktop entry string value: no line breaks.
fn plain(value: &str) -> String {
    value.replace(['\n', '\r'], " ")
}

/// `Exec` quoting: the path in double quotes with the double quote, the
/// backtick, the dollar sign and the backslash escaped, then `%` doubled so no field code is read.
fn exec(path: &str) -> String {
    let mut quoted = String::from('"');
    for c in path.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    quoted.replace('%', "%%")
}

pub(super) fn render(identity: &Identity, executable: &str) -> String {
    let body = TEMPLATE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{body}\n")
        .replace("@NAME@", &plain(identity.display_name))
        .replace("@EXEC@", &exec(executable))
        .replace("@APP_ID@", identity.app_id)
        .replace("@SCHEME@", identity.scheme)
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if std::fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)
}

fn system_entry(file: &str) -> Option<PathBuf> {
    let dirs = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_owned());
    std::env::split_paths(&dirs)
        .map(|d| d.join("applications").join(file))
        .find(|p| p.exists())
}

fn register(identity: &Identity) -> Result<(), String> {
    if !valid_id(identity.app_id) || !valid_id(identity.scheme) {
        return Err(format!("{:?} or {:?} is not a valid id", identity.app_id, identity.scheme));
    }
    let file = format!("{}.desktop", identity.app_id);
    if let Some(system) = system_entry(&file) {
        tracing::info!(entry = %system.display(), "a system package provides the desktop entry");
        claim_scheme(identity, &file);
        return Ok(());
    }
    let data = xdg("XDG_DATA_HOME", ".local/share").ok_or("no XDG data directory")?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.to_str().ok_or("the executable path is not UTF-8")?;
    let icon_path = data.join(format!("icons/hicolor/256x256/apps/{}.png", identity.app_id));
    write_if_changed(&icon_path, icon::PNG).map_err(|e| e.to_string())?;
    let entry = data.join("applications").join(&file);
    write_if_changed(&entry, render(identity, exe).as_bytes()).map_err(|e| e.to_string())?;
    claim_scheme(identity, &file);
    Ok(())
}

// Why: a handler the user or another package chose is theirs; the scheme is
// claimed only when `xdg-mime` names none. A missing `xdg-mime` is logged,
// not fatal: the entry alone still gives the launcher and the window match.
fn claim_scheme(identity: &Identity, file: &str) {
    let mime = format!("x-scheme-handler/{}", identity.scheme);
    let current = Command::new(XDG_MIME).args(["query", "default", &mime]).output();
    match current {
        Ok(out) if out.status.success() && !String::from_utf8_lossy(&out.stdout).trim().is_empty() => {},
        Ok(_) => match Command::new(XDG_MIME).args(["default", file, &mime]).status() {
            Ok(status) if status.success() => {},
            Ok(status) => tracing::warn!(%status, "xdg-mime did not take the link scheme"),
            Err(error) => tracing::warn!(%error, "xdg-mime did not run"),
        },
        Err(error) => tracing::warn!(%error, "xdg-mime did not run"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_names_the_app_by_its_id_and_quotes_the_executable() {
        let entry = render(&super::super::HARNESS, "/opt/my app/harness");
        assert!(entry.contains(&format!("Name={}\n", super::super::HARNESS.display_name)));
        assert!(entry.contains("Exec=\"/opt/my app/harness\" %u\n"));
        assert!(entry.contains(&format!("StartupWMClass={}\n", super::super::HARNESS.app_id)));
        assert!(entry.contains(&format!("MimeType=x-scheme-handler/{};", super::super::HARNESS.scheme)));
        assert!(!entry.contains('@'));
    }

    #[test]
    fn exec_escapes_what_a_desktop_entry_reads_specially() {
        assert_eq!(exec("/a\"$b%"), "\"/a\\\"\\$b%%\"");
    }
}
