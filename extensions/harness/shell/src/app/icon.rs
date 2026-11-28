//! The app icon carried in the binary and the window icon made from it.
//!
//! Only X11 takes a window icon from the app. Windows uses icon resource 1 of
//! the executable (`resources/windows/harness.rc`), macOS the bundle's icon
//! file, and a Wayland compositor the desktop entry named by the app id.

use std::sync::Arc;

use image::{ImageFormat, RgbaImage};

/// The 256 px app icon, PNG-encoded (`assets/icons/icon.png`).
pub const PNG: &[u8] = include_bytes!("../../assets/icons/icon.png");

pub(crate) fn window_icon() -> Option<Arc<RgbaImage>> {
    match image::load_from_memory_with_format(PNG, ImageFormat::Png) {
        Ok(decoded) => Some(Arc::new(decoded.into_rgba8())),
        Err(error) => {
            tracing::warn!(error = %error, "the window icon did not decode");
            None
        },
    }
}
