//! The system's accent colour, which a host hands over at install: a theme
//! that follows it (`Embedded::follows_system_accent`) takes it for the
//! primary action's fill and the focus ring, each moved toward black or
//! white by the least step that keeps its contrast (WCAG 2: the on-accent
//! text on the fill, the ring against the page).

use std::sync::OnceLock;

use rune::Color;
use rune_kit::Kit;

/// What a host knows at install beyond the theme; the default changes
/// nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct InstallOptions {
    pub system_accent: Option<Color>,
}

static SYSTEM_ACCENT: OnceLock<Color> = OnceLock::new();

// Why: text against its fill, WCAG AA; a focus ring against the page, WCAG
// 1.4.11; a twentieth is the step a colour moves by toward a ratio.
const TEXT: f32 = 4.5;
const NON_TEXT: f32 = 3.0;
const FLARE: f32 = 0.05;
const STEP: f32 = 0.05;
const MIDDLE: f32 = 0.5;

pub(crate) fn set(accent: Option<Color>) -> bool {
    accent.is_none_or(|c| SYSTEM_ACCENT.set(c).is_ok())
}

/// The accent the host handed over, if any.
#[must_use]
pub fn system_accent() -> Option<Color> {
    SYSTEM_ACCENT.get().copied()
}

fn ratio(a: Color, b: Color) -> f32 {
    let (x, y) = (a.luminance(), b.luminance());
    (x.max(y) + FLARE) / (x.min(y) + FLARE)
}

fn away(from: Color) -> Color {
    if from.luminance() > MIDDLE {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

pub(crate) fn reaching(colour: Color, against: Color, min: f32) -> Color {
    let toward = away(against);
    let mut t = 0.0;
    let mut out = colour;
    while ratio(out, against) < min && t < 1.0 {
        t += STEP;
        out = colour.mix(toward, t.min(1.0));
    }
    out
}

pub(crate) fn follow(kit: &mut Kit, accent: Color) {
    let accent = accent.alpha(1.0);
    let fill = reaching(accent, kit.c.text_contrast, TEXT);
    let ring = reaching(accent, kit.c.bg_base, NON_TEXT);
    let c = &mut kit.c;
    c.bg_accent = fill;
    c.bg_contrast = fill;
    c.bg_icon_button_contrast = fill;
    c.border_focus = ring;
    c.border_active = ring;
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn rgb(r: f32, g: f32, b: f32) -> Color {
        Color { r, g, b, a: 1.0 }
    }

    #[test]
    fn a_pale_accent_is_deepened_until_white_text_reads_on_it() {
        let pale = rgb(0.8, 0.9, 1.0);
        let fill = reaching(pale, Color::WHITE, TEXT);
        assert!(ratio(fill, Color::WHITE) >= TEXT);
    }

    #[test]
    fn an_accent_that_already_reads_is_kept() {
        let deep = rgb(0.0, 0.15, 0.5);
        assert_eq!(reaching(deep, Color::WHITE, TEXT), deep);
    }

    #[test]
    fn a_dark_accent_is_lifted_against_a_dark_page() {
        let page = rgb(0.1, 0.1, 0.1);
        let ring = reaching(rgb(0.1, 0.1, 0.4), page, NON_TEXT);
        assert!(ratio(ring, page) >= NON_TEXT);
    }
}
