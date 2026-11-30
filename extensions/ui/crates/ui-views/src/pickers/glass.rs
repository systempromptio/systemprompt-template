//! The overlay surface of the modal picker and the permission request. The
//! native bar allows glass on overlays (05-native-feel N5), but Rune draws a
//! backdrop blur only on its GPU path, and on Windows, pinned to the CPU
//! renderer (NF-19, NF-35), asking for one brought up a GPU device and text
//! lost its glyphs (walk `bed91790`, `20-approvals/05-denied`). So the
//! overlay is the raised fill, opaque, until the GPU path draws text whole.

use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

#[must_use]
pub fn glass(t: &Tokens, el: El, fill: Elevation) -> El {
    el.fill(surface::fill(t, fill))
}
