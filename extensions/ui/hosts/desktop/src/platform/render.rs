//! NF-19, N10: the window draws whether or not a GPU device is found.
//!
//! Rune opens an opaque window on its CPU renderer and hands it to the GPU in
//! the background once a device is made (`CpuFirst::Auto`). Where no device
//! can be made, or only a software one (WARP, lavapipe, llvmpipe), the window
//! stays on the CPU renderer and keeps drawing; a frame that needs a
//! GPU-only effect asks for a device again then. The host names that mode
//! explicitly so a Rune default change cannot drop the CPU path, and lets the
//! user pin it: `HARNESS_RENDERER=cpu` (never hand over), `=gpu` (GPU only,
//! no CPU fallback), `=auto` (CPU first, then the GPU), on every system;
//! on macOS `=cpu` also keeps the window opaque, without the vibrancy.
//!
//! The default is `auto` on every platform. On Windows the window once drew
//! with letters and icons missing after Rune handed it to the GPU (NF-35):
//! the hand-over's warm frame marked an empty atlas as the first upload, so
//! the masks the CPU renderer had placed never reached the GPU. The Rune
//! fork the workspace pins until upstream takes it (R8) fixes that.

use systemprompt_ui_views::components::theme::rune::{App, CpuFirst};

const VAR: &str = "HARNESS_RENDERER";

pub(super) fn mode(value: Option<&str>) -> CpuFirst {
    match value.map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("cpu") => CpuFirst::Only,
        Some(v) if v.eq_ignore_ascii_case("gpu") => CpuFirst::Off,
        Some(v) if v.eq_ignore_ascii_case("auto") => CpuFirst::Auto,
        _ => DEFAULT,
    }
}

const DEFAULT: CpuFirst = CpuFirst::Auto;

fn chosen() -> CpuFirst {
    // Why: discard-ok: an unset or non-UTF-8 override leaves the default mode.
    let value = std::env::var(VAR).ok();
    mode(value.as_deref())
}

// Why: a window pinned to the CPU renderer opens opaque, so the systems'
// materials ask this rather than reading the override themselves; Linux
// opens no material.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(super) fn cpu_pinned() -> bool {
    chosen() == CpuFirst::Only
}

pub(super) fn choose<S: 'static>(app: App<S>) -> App<S> {
    let mode = chosen();
    tracing::info!(?mode, "the renderer mode");
    app.cpu_first(mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_is_the_default_and_the_cpu_path_can_be_pinned() {
        assert_eq!(mode(None), CpuFirst::Auto);
        assert_eq!(mode(Some("auto")), CpuFirst::Auto);
        assert_eq!(mode(Some("cpu")), CpuFirst::Only);
        assert_eq!(mode(Some(" GPU ")), CpuFirst::Off);
        assert_eq!(mode(Some("other")), DEFAULT);
    }
}
