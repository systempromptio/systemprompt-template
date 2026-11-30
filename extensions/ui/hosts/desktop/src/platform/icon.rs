//! The app icon carried in the binary: the brand mark from
//! `assets/icons/icon.png` (written by `assets/icons/generate.py` from the
//! site's icon), shown on the window, the taskbar, the dock and the switcher,
//! and drawn smaller for the tray.

use systemprompt_ui_views::components::theme::rune::{self, TrayIcon};

pub(super) const PNG: &[u8] = include_bytes!("../../assets/icons/icon.png");

// Why: Tray icons are drawn at 16 to 32 px; 32 keeps a sharp mark at 200 %.
const TRAY_PX: u32 = 32;

// Why: Names the icon every window opened from now on carries. Before `run`:
// Windows and Linux read it when a window is made.
pub(super) fn install() {
    if let Err(error) = rune::set_app_icon(PNG) {
        tracing::error!(%error, "the app icon was not set; windows show the system's default icon");
    }
    super::os::icon_resource();
}

pub(super) fn tray_icon() -> Option<TrayIcon> {
    let decoded = match image::load_from_memory_with_format(PNG, image::ImageFormat::Png) {
        Ok(decoded) => decoded,
        Err(error) => {
            tracing::error!(%error, "the tray icon did not decode");
            return None;
        },
    };
    let small = image::imageops::resize(
        &decoded.into_rgba8(),
        TRAY_PX,
        TRAY_PX,
        image::imageops::FilterType::Lanczos3,
    );
    Some(TrayIcon::rgba(TRAY_PX, TRAY_PX, small.into_raw()))
}
