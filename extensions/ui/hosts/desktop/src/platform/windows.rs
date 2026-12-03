//! Windows: the executable's icon resource 1 (`build.rs`,
//! `resources/windows/harness.rc`) is the window, taskbar and Alt+Tab icon,
//! loaded at the size each place draws it. The per-user installer
//! (`packaging/harness/windows/harness.nsi`) writes the Start-menu shortcut
//! with the same icon, which the user pins to the taskbar; the running window
//! and the shortcut share the executable path, so a pinned button and the
//! window are one taskbar button. The installer also registers the link
//! scheme, so the running app registers nothing.

use std::path::PathBuf;

use systemprompt_ui_views::components::theme::rune::{
    self, App, Cx, MenuItem, Titlebar, WindowBackdrop, WindowOptions,
};

use super::Identity;
use crate::owned_thread::OwnedThread;

const ICON_RESOURCE: u16 = 1;

pub(super) fn icon_resource() {
    rune::set_app_icon_resource(ICON_RESOURCE);
}

pub(super) fn before_window(identity: &Identity) -> Option<OwnedThread> {
    tracing::debug!(
        scheme = identity.scheme(),
        "the installer registers the URL scheme"
    );
    None
}

// Why: Native caption buttons: the system frame, or with the view's own bar
// Rune keeps minimize, maximize (with the Windows 11 snap layouts) and close
// over its trailing edge, plus Aero Snap and the Alt+Space window menu.
pub(super) fn window<S: 'static>(app: App<S>, titlebar: Option<f32>) -> App<S> {
    let app = material(app);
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

pub(super) fn native_failure(title: &str, text: &str) {
    // Why: discard-ok: the box has one button; its answer says nothing.
    let _closed = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(title)
        .set_description(text)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

// Why: `%LOCALAPPDATA%\systemprompt\<product>\logs`, beside the data root the
// installer leaves in place on uninstall.
pub(super) fn log_dir(identity: &Identity) -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
    Some(
        base.join("systemprompt")
            .join(identity.display_name())
            .join("logs"),
    )
}

// Why: Fluent's window ground is Mica Alt (native bar N5): the window is
// transparent over it and the view clears to transparent while Windows
// draws it. `HARNESS_MATERIAL` (mica, micaalt, acrylic, none) picks another
// for a walk, and the CPU renderer asks for none: Rune opens a transparent
// window on the GPU whatever the renderer setting says.
fn material<S: 'static>(app: App<S>) -> App<S> {
    let cpu = super::render::cpu_pinned();
    let material = match std::env::var("HARNESS_MATERIAL") {
        Ok(material) => Some(material),
        Err(std::env::VarError::NotPresent) => None,
        Err(error) => {
            tracing::warn!(%error, "HARNESS_MATERIAL is not text; the default material is drawn");
            None
        },
    };
    let backdrop = match material.as_deref().map(str::trim) {
        _ if cpu => return app,
        Some(v) if v.eq_ignore_ascii_case("none") => return app,
        Some(v) if v.eq_ignore_ascii_case("mica") => WindowBackdrop::Mica,
        Some(v) if v.eq_ignore_ascii_case("acrylic") => WindowBackdrop::Acrylic,
        _ => WindowBackdrop::MicaAlt,
    };
    tracing::info!(?backdrop, "the window draws over a system material");
    app.window_options(WindowOptions {
        transparent: true,
        ..WindowOptions::default()
    })
    .window_backdrop(backdrop)
}
