//! What this frame can afford (native bar N5, section 4.2), and the walk's
//! reduced-motion override.
//!
//! `HARNESS_REDUCE_MOTION=1` (the walk's `--reduce-motion`) is read once,
//! logged as the renderer choice is, and held over the system's Reduce Motion
//! and the person's choice through Rune's per-commit `Cx::reduced_motion`
//! (`look`), so every view and the environment read it.

use std::sync::OnceLock;
use std::time::Duration;

use systemprompt_ui_views::components::environment::{self, Environment};
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::{Cx, RendererKind, Tx};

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
    environment::set_native_material(crate::platform::NATIVE_MATERIAL);
    environment::set_glass(crate::platform::glass());
    environment::set(Environment::from_system(
        crate::platform::material_live(cx),
        crate::platform::window_focused(),
        cx.is_reduced_motion(),
        cx.system_reduced_transparency(),
        cx.renderer_kind() == RendererKind::Cpu,
    ));
}

// Why: the composer's send lift and empty-Enter shake move on the frame
// clock; a stamp from the key or press reaches here in that frame's poll.
// Reduced motion is the person's choice or the walk's override (the
// system's own setting only shortens the tint the view already draws).
pub(super) fn step_send(app: &mut LiveApp, now: f64) -> bool {
    if app.composer.motion.is_none() {
        return false;
    }
    let reduced = app.look().reduce_motion.reduced(false) || reduce_motion();
    app.composer.tick(current().tokens(false), now, reduced)
}

// Why: commit every frame the motion ran, one more as it ends, and ask for
// the next frame while it still moves.
pub(super) fn send(app: &mut LiveApp, now: f64, tx: &mut Tx) -> bool {
    let ran = app.composer.motion.is_some();
    if step_send(app, now) {
        tx.wake_after(Duration::ZERO);
    }
    ran
}
