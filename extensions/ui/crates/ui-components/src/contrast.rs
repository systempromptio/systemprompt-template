//! Contrast between theme colours, by the WCAG 2 relative-luminance formula,
//! for components that pick among tokens by what a pairing must reach.

use crate::theme::rune::Color;

// Why: text against its background, WCAG AA.
pub const TEXT: f32 = 4.5;
// Why: a control's boundary against what surrounds it, WCAG 1.4.11.
pub const NON_TEXT: f32 = 3.0;
// Why: a placeholder shape against its container: visible, never
// mistaken for content.
pub const PLACEHOLDER: f32 = 1.15;

// Why: WCAG's offset for the flare of a display, added to both luminances.
const FLARE: f32 = 0.05;
// Why: the step a fill is deepened by when no token reaches a ratio; a
// twentieth keeps the result within one step of the least change.
const STEP: f32 = 0.05;

#[must_use]
pub fn ratio(a: Color, b: Color) -> f32 {
    let (x, y) = (a.luminance(), b.luminance());
    (x.max(y) + FLARE) / (x.min(y) + FLARE)
}

// Why: The first candidate that reaches `min` against `against`, or the one
// that comes closest when none does.
#[must_use]
pub fn first_reaching(candidates: &[Color], against: Color, min: f32) -> Color {
    candidates
        .iter()
        .copied()
        .find(|c| ratio(*c, against) >= min)
        .or_else(|| {
            candidates
                .iter()
                .copied()
                .max_by(|a, b| ratio(*a, against).total_cmp(&ratio(*b, against)))
        })
        .unwrap_or(against)
}

// Why: `fill` mixed toward `toward` by the least step at which `ink` on it
// reaches `min`; for a theme that declares no fill dark enough for its ink.
#[must_use]
pub fn deepen(fill: Color, ink: Color, toward: Color, min: f32) -> Color {
    let mut t = 0.0;
    let mut out = fill;
    while ratio(out, ink) < min && t < 1.0 {
        t += STEP;
        out = fill.mix(toward, t.min(1.0));
    }
    out
}
