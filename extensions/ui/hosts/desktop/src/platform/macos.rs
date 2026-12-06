//! macOS: the bundle (`packaging/harness/macos/bundle.sh`) carries the icon,
//! the bundle identifier and the URL scheme, so the Dock, the switcher and
//! `LaunchServices` know the app before it runs. The app keeps running with no
//! window open, as Mac apps do: the Dock icon and the menu-bar item bring the
//! window back.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use systemprompt_ui_views::components::theme::rune::{
    self, App, AppIcon, Cx, MenuItem, SystemMaterial, Titlebar, WindowOptions,
};

use super::Identity;
use crate::owned_thread::OwnedThread;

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

pub(super) fn before_window(identity: &Identity) -> Option<OwnedThread> {
    tracing::debug!(
        scheme = identity.scheme(),
        "the bundle declares the URL scheme"
    );
    None
}

// Why: The traffic lights over a full-size content view, and the standard menu
// items every Mac app has (Edit: Undo, Redo, Cut, Copy, Paste, Select All;
// Window: Minimize, Close) with their key equivalents.
pub(super) fn window<S: 'static>(app: App<S>, titlebar: Option<f32>) -> App<S> {
    let app = material(app.standard_menus().keep_running());
    match titlebar {
        Some(height) => app.titlebar(Titlebar::new(height)),
        None => app,
    }
}

static TRANSPARENT: AtomicBool = AtomicBool::new(false);

// Why: AppKit composites a vibrancy view (NSVisualEffectView) only under a
// transparent window, and Rune hosts it per element (the frame's root asks
// for it), so the window only opens transparent. `HARNESS_MATERIAL=none`
// and the CPU renderer keep it opaque, as on Windows.
fn material<S: 'static>(app: App<S>) -> App<S> {
    let opaque =
        std::env::var("HARNESS_MATERIAL").is_ok_and(|v| v.trim().eq_ignore_ascii_case("none"));
    if super::render::cpu_pinned() || opaque {
        return app;
    }
    TRANSPARENT.store(true, Ordering::Relaxed);
    tracing::info!("the window draws over the sidebar vibrancy material");
    app.window_options(WindowOptions {
        transparent: true,
        ..WindowOptions::default()
    })
}

// Why: macOS has no window-wide backdrop; its vibrancy is live whenever the
// window opened transparent.
pub(super) fn material_live<S: 'static>(_cx: &Cx<S>) -> bool {
    TRANSPARENT.load(Ordering::Relaxed)
}

// Why: the app's own commands in the menu bar beside the standard menus,
// each in its group's menu with its key equivalent.
pub(super) fn menus<S: 'static>(app: App<S>, items: Vec<MenuItem<S>>) -> App<S> {
    items.into_iter().fold(app, App::menu_item)
}

pub(super) fn native_failure(title: &str, _text: &str) {
    tracing::debug!(
        title,
        "no system message box is used here; standard error and the log carry it"
    );
}

// Why: `~/Library/Logs/<product>`, where Console finds it.
pub(super) fn log_dir(identity: &Identity) -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    Some(home.join("Library/Logs").join(identity.display_name()))
}

// Why: AppKit's glass sidebar arrived in macOS 26; before it the window
// keeps the sidebar vibrancy it always had (DynWork's glass.ts SINCE).
const GLASS_SINCE: u32 = 26;

pub(super) fn sidebar_material(major: Option<u32>) -> SystemMaterial {
    match major {
        Some(major) if major >= GLASS_SINCE => SystemMaterial::Glass,
        _ => SystemMaterial::Sidebar,
    }
}

pub(super) fn major_of(version: &str) -> Option<u32> {
    version.trim().split('.').next()?.parse().ok()
}

// Why: read once from the kernel's product version; an answer that does not
// read keeps the vibrancy.
fn macos_major() -> Option<u32> {
    static MAJOR: OnceLock<Option<u32>> = OnceLock::new();
    *MAJOR.get_or_init(|| {
        let out = std::process::Command::new("sysctl")
            .args(["-n", "kern.osproductversion"])
            .output()
            .ok()?;
        major_of(&String::from_utf8_lossy(&out.stdout))
    })
}

pub(super) fn glass() -> bool {
    sidebar_material(macos_major()) == SystemMaterial::Glass
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_26_and_later_draw_glass_and_earlier_keep_the_vibrancy() {
        assert_eq!(sidebar_material(Some(26)), SystemMaterial::Glass);
        assert_eq!(sidebar_material(Some(27)), SystemMaterial::Glass);
        assert_eq!(sidebar_material(Some(15)), SystemMaterial::Sidebar);
        assert_eq!(sidebar_material(None), SystemMaterial::Sidebar);
    }

    #[test]
    fn the_major_version_reads_from_the_product_version() {
        assert_eq!(major_of("26.1\n"), Some(26));
        assert_eq!(major_of("15"), Some(15));
        assert_eq!(major_of(""), None);
    }
}
