//! Windows: the executable's icon resource 1 (`build.rs`,
//! `resources/windows/harness.rc`) is the window, taskbar and Alt+Tab icon,
//! loaded at the size each place draws it. The per-user installer
//! (`packaging/harness/windows/harness.nsi`) writes the Start-menu shortcut
//! with the same icon, which the user pins to the taskbar; the running window
//! and the shortcut share the executable path, so a pinned button and the
//! window are one taskbar button. The installer also registers the link
//! scheme, so the running app registers nothing.

use std::path::PathBuf;

use systemprompt_ui_views::components::theme::rune::{self, App, Titlebar, WindowBackdrop, WindowOptions};

use super::Identity;

/// The icon resource `harness.rc` declares.
const ICON_RESOURCE: u16 = 1;

pub(super) fn icon_resource() {
    rune::set_app_icon_resource(ICON_RESOURCE);
}

pub(super) fn before_window(identity: &Identity) {
    tracing::debug!(scheme = identity.scheme(), "the installer registers the URL scheme");
}

/// Native caption buttons: the system frame, or with the view's own bar Rune
/// keeps minimize, maximize (with the Windows 11 snap layouts) and close over
/// its trailing edge, plus Aero Snap and the Alt+Space window menu.
pub(super) fn window<S: 'static>(app: App<S>, titlebar: Option<f32>) -> App<S> {
    let app = material(app);
    match titlebar {
        Some(height) => app.titlebar(Titlebar::new(height)),
        None => app,
    }
}

/// `%LOCALAPPDATA%\systemprompt\<product>\logs`, beside the data root the
/// installer leaves in place on uninstall.
pub(super) fn log_dir(identity: &Identity) -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
    Some(base.join("systemprompt").join(identity.display_name()).join("logs"))
}

// Why: spike (HARNESS_MATERIAL=mica|micaalt|acrylic|none): a transparent
// window over a system backdrop, so the walk can capture each material.
fn material<S: 'static>(app: App<S>) -> App<S> {
    let backdrop = match std::env::var("HARNESS_MATERIAL").ok().as_deref().map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("mica") => WindowBackdrop::Mica,
        Some(v) if v.eq_ignore_ascii_case("micaalt") => WindowBackdrop::MicaAlt,
        Some(v) if v.eq_ignore_ascii_case("acrylic") => WindowBackdrop::Acrylic,
        _ => return app,
    };
    tracing::info!(?backdrop, "spike: the window draws over a system backdrop");
    app.window_options(WindowOptions {
        transparent: true,
        ..WindowOptions::default()
    })
    .window_backdrop(backdrop)
}
