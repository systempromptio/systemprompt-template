//! The one glass the native bar allows (05-native-feel N5), on overlays and
//! the tab strip only: the surface's own fill made translucent over a single
//! level of backdrop blur, so what lies behind reads as depth and not as
//! content. Under reduced transparency Rune draws the fill alone. The blur is
//! drawn on Rune's GPU path; a CPU-started window hands over to the GPU for
//! it (on Windows whole since the Rune fork's hand-over fix, R8).

use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

// Why: how much of the fill stays opaque: enough that text over a busy
// conversation keeps its contrast, little enough that the blur shows.
const OPACITY: f32 = 0.72;

// Why: the blur's spread is the space scale's large step, one level for
// every glass surface, so two overlays never read as two materials.
#[must_use]
pub fn glass(t: &Tokens, el: El, fill: Elevation) -> El {
    el.backdrop_blur(t.layout.space.lg)
        .fill(t.kit.alpha(surface::fill(t, fill), OPACITY))
}
