//! What this frame can afford (native bar N5, section 4.2), and the walk's
//! reduced-motion override.
//!
//! `HARNESS_REDUCE_MOTION=1` (the walk's `--reduce-motion`) is read once,
//! logged as the renderer choice is, and held over the system's Reduce Motion
//! and the person's choice through Rune's per-commit `Cx::reduced_motion`
//! (`look`), so every view and the environment read it.

use std::sync::OnceLock;

use systemprompt_ui_views::components::environment::{self, Environment};
use systemprompt_ui_views::components::theme::rune::{Cx, RendererKind};

use super::LiveApp;

const VAR: &str = "HARNESS_REDUCE_MOTION";

static FORCED: OnceLock<bool> = OnceLock::new();

#[must_use]
pub fn forced(value: Option<&str>) -> bool {
    value
        .map(str::trim)
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

#[must_use]
pub fn reduce_motion() -> bool {
    *FORCED.get_or_init(|| {
        // Why: discard-ok: an unset override leaves the system's setting.
        let value = std::env::var(VAR).ok();
        let on = forced(value.as_deref());
        tracing::info!(forced = on, "the reduced-motion override");
        on
    })
}

// Why: the window material only while the system draws it (Windows'
// backdrop accepted, or macOS' window transparent) and the window is focused
// and nothing asks for less; the signature
// moments only off reduced motion, reduced transparency and the CPU
// renderer. Rune reports no battery saver, so that switch waits on it.
pub(super) fn environment(app: &LiveApp, cx: &mut Cx<LiveApp>) {
    super::look::apply(app, cx);
    systemprompt_ui_views::components::motion::set_reduced(cx.is_reduced_motion());
    environment::set_native_material(crate::platform::NATIVE_MATERIAL);
    environment::set(Environment::from_system(
        crate::platform::material_live(cx),
        crate::platform::window_focused(),
        cx.is_reduced_motion(),
        cx.system_reduced_transparency(),
        cx.renderer_kind() == RendererKind::Cpu,
    ));
}
