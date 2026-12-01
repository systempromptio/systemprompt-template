//! macOS: the bundle (`packaging/harness/macos/bundle.sh`) carries the icon,
//! the bundle identifier and the URL scheme, so the Dock, the switcher and
//! LaunchServices know the app before it runs. The app keeps running with no
//! window open, as Mac apps do: the Dock icon and the menu-bar item bring the
//! window back.

use std::path::PathBuf;

use systemprompt_ui_views::components::theme::rune::{self, App, AppIcon, MenuItem, Titlebar};

use super::Identity;

// Why: Started from its bundle, the Dock shows the bundle's compiled icon,
// which keeps the system's dark and tinted styles; a bare binary (a dev build)
// shows the embedded one.
pub(super) fn icon_resource() {
    let bundled = std::env::current_exe().is_ok_and(|exe| {
        exe.components()
            .any(|part| part.as_os_str().to_string_lossy().ends_with(".app"))
    });
    if bundled && let Err(error) = rune::set_app_icon_choice(AppIcon::Bundle) {
        tracing::warn!(%error, "the bundle's icon was not handed back to the Dock");
    }
}

pub(super) fn before_window(identity: &Identity) {
    tracing::debug!(
        scheme = identity.scheme(),
        "the bundle declares the URL scheme"
    );
}

// Why: The traffic lights over a full-size content view, and the standard menu
// items every Mac app has (Edit: Undo, Redo, Cut, Copy, Paste, Select All;
// Window: Minimize, Close) with their key equivalents.
pub(super) fn window<S: 'static>(app: App<S>, titlebar: Option<f32>) -> App<S> {
    let app = app.standard_menus().keep_running();
    match titlebar {
        Some(height) => app.titlebar(Titlebar::new(height)),
        None => app,
    }
}

// Why: the app's own commands in the menu bar beside the standard menus,
// each in its group's menu with its key equivalent.
pub(super) fn menus<S: 'static>(app: App<S>, items: Vec<MenuItem<S>>) -> App<S> {
    items.into_iter().fold(app, App::menu_item)
}

// Why: `~/Library/Logs/<product>`, where Console finds it.
pub(super) fn log_dir(identity: &Identity) -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    Some(home.join("Library/Logs").join(identity.display_name()))
}
