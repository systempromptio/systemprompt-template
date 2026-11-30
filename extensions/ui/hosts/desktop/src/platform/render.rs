//! NF-19, N10: the window draws whether or not a GPU device is found.
//!
//! Rune opens an opaque window on its CPU renderer and hands it to the GPU in
//! the background once a device is made (`CpuFirst::Auto`). Where no device
//! can be made, or only a software one (WARP, lavapipe, llvmpipe), the window
//! stays on the CPU renderer and keeps drawing; a frame that needs a
//! GPU-only effect asks for a device again then. The host names that mode
//! explicitly so a Rune default change cannot drop the CPU path, and lets the
//! user pin it: `HARNESS_RENDERER=cpu` (never hand over), `=gpu` (GPU only,
//! no CPU fallback), `=auto` (CPU first, then the GPU). macOS always has
//! Metal and ignores it.
//!
//! The default is `auto` everywhere but Windows. There the window drew with
//! letters and icons missing once Rune handed it to the GPU (seen on Windows
//! 11, 2026-11-30, Rune at the pin) and drew whole on the CPU renderer, so
//! Windows stays on the CPU renderer until that is fixed upstream.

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

#[cfg(windows)]
const DEFAULT: CpuFirst = CpuFirst::Only;
#[cfg(not(windows))]
const DEFAULT: CpuFirst = CpuFirst::Auto;

pub(super) fn choose<S: 'static>(app: App<S>) -> App<S> {
    let value = std::env::var(VAR).ok();
    let mode = mode(value.as_deref());
    tracing::info!(?mode, "the renderer mode");
    app.cpu_first(mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cpu_path_is_the_default_and_can_be_pinned() {
        assert_eq!(mode(None), DEFAULT);
        assert_eq!(mode(Some("auto")), CpuFirst::Auto);
        assert_eq!(mode(Some("cpu")), CpuFirst::Only);
        assert_eq!(mode(Some(" GPU ")), CpuFirst::Off);
        assert_eq!(mode(Some("other")), DEFAULT);
    }
}
