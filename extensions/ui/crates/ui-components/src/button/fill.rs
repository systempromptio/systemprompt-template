//! The fills a button kind stands on: the secondary fill that separates a
//! control from an opaque ground, the subtle control fill that replaces it
//! over the window's material, and the danger fill white reads on.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::Color;

use crate::contrast::{self, ratio};
use crate::feedback::Tone;

// Why: The fill of a secondary button: the first raised layer that stands
// off both grounds a control sits on, the window (`page`) and a card
// (`layer_01`), since it has no outline to separate it.
#[must_use]
pub fn secondary_fill(t: &Tokens) -> Color {
    let c = &t.kit.c;
    let weakest = |fill: Color| ratio(fill, c.page).min(ratio(fill, c.layer_01));
    let candidates = [c.layer_02, c.layer_03, c.layer_04];
    candidates
        .into_iter()
        .find(|fill| weakest(*fill) >= SEPARATE)
        .or_else(|| {
            candidates
                .into_iter()
                .max_by(|a, b| weakest(*a).total_cmp(&weakest(*b)))
        })
        .unwrap_or(c.layer_02)
}

// Why: The fill white text sits on in a danger button, at AA: the theme's
// danger mark when white reads on it, else its danger text colour, else the
// mark deepened toward black (a theme with no dark danger fill, the dark
// scheme here; listed in the hand-off for the theme crate).
#[must_use]
pub fn danger_fill(t: &Tokens) -> Color {
    let c = &t.kit.c;
    let solid = Tone::Danger.colors(t).solid;
    let fill = contrast::first_reaching(&[solid, c.danger.fg], c.white, contrast::TEXT);
    contrast::deepen(fill, c.white, c.black, contrast::TEXT)
}

// Why: Fluent's subtle control fill over the material: the text colour at a
// few percent, so a secondary control darkens the glass in light and lifts
// it in dark and the texture shows through, never an opaque white box. On
// an opaque ground it is the secondary fill, which must stand off it alone.
#[must_use]
pub fn control_fill(t: &Tokens) -> Color {
    if crate::environment::get().material {
        t.kit.c.text_base.alpha(SUBTLE_FILL)
    } else {
        secondary_fill(t)
    }
}

// Why: the least luminance ratio at which two flat fills read as two
// surfaces side by side.
const SEPARATE: f32 = 1.1;

// Why: Fluent's subtle fill strength, a tint the material reads through.
const SUBTLE_FILL: f32 = 0.06;
