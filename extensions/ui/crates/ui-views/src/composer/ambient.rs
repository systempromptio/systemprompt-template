//! The empty session's mark: the product's wordmark, the code mark in the
//! accent and the word in a quiet ink, over one tight, still glow in the
//! accent. Both are decoration, hidden from readers. Nothing here loops and
//! nothing spans the page: the ground behind the mark stays flat.

use systemprompt_ui_components::surface::{WORDMARK_GRID, wordmark};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el};

pub const MARK_KEY: &str = "empty-mark";
pub const HALO_KEY: &str = "wordmark-halo";

// Why: the wordmark's width in rows: wide enough to read as the page's
// mark, narrow enough to sit well inside the reading column at Regular.
const WATERMARK_IN_ROWS: f32 = 14.0;
// Why: the code mark close to the full accent and the word a clear step
// under the body ink, so the mark reads as the brand at a glance and still
// sits behind the field it heads.
const WATERMARK_INK: f32 = 0.22;
const WATERMARK_MARK: f32 = 0.85;
// Why: the glow's radii as shares of the wordmark's width and height. It
// ends inside the word's width and a little over a line above and below, so
// it lights the mark and never becomes a wash across the page.
const HALO_ACROSS: f32 = 0.42;
const HALO_TALL: f32 = 1.8;
// Why: an eased falloff (smoothstep at five points) that reaches nothing at
// the rim, so the glow has no edge.
const FALLOFF: [(f32, f32); 5] = [
    (0.0, 1.0),
    (0.25, 0.84),
    (0.5, 0.5),
    (0.75, 0.16),
    (1.0, 0.0),
];

fn width(t: &Tokens) -> f32 {
    t.layout.row * WATERMARK_IN_ROWS
}

// Why: the glow's two radii in points, from the wordmark's own box.
fn halo_radii(t: &Tokens) -> [f32; 2] {
    let wide = width(t);
    let tall = wide * WORDMARK_GRID[1] / WORDMARK_GRID[0];
    [wide * HALO_ACROSS, tall * HALO_TALL]
}

fn halo(t: &Tokens) -> El {
    let [across, tall] = halo_radii(t);
    let wide = width(t);
    let high = wide * WORDMARK_GRID[1] / WORDMARK_GRID[0];
    // Why: the glow's box reaches its radii past the wordmark's, so the
    // falloff ends inside the box and is never cut.
    let (x, y) = (
        -(across - wide / 2.0).max(t.layout.space.none),
        -(tall - high / 2.0).max(t.layout.space.none),
    );
    let fx = &t.effects;
    el().key(HALO_KEY)
        .pin(Some(x), Some(y), Some(x), Some(y))
        .radial_gradient(
            [0.5, 0.5],
            [across, tall],
            FALLOFF.map(|(at, k)| (at, fx.glow.alpha(fx.halo_strength * k))),
        )
        .a11y_hidden()
}

#[must_use]
pub(crate) fn watermark(t: &Tokens) -> El {
    let c = &t.kit.c;
    col()
        .key(MARK_KEY)
        .items_center()
        .a11y_hidden()
        .child(halo(t))
        .child(wordmark(
            "watermark",
            width(t),
            c.text_base.alpha(WATERMARK_INK),
            c.icon_accent.alpha(WATERMARK_MARK),
        ))
}

#[cfg(test)]
mod tests {
    use systemprompt_ui_components::theme::rune::Color;
    use systemprompt_ui_components::theme::{Embedded, UiTheme};

    use super::*;

    // Why: with no dither a colour step wider than this many points shows
    // as a ring on the CPU renderer; the page-wide wash this replaced had
    // steps of about forty.
    const WIDEST_STEP: f32 = 10.0;

    fn channels(c: Color) -> [f32; 3] {
        let hex = c.hex();
        [1, 3, 5].map(|at| {
            hex.get(at..at + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .map_or(0.0, f32::from)
        })
    }

    #[test]
    fn the_glow_is_steep_enough_to_draw_without_rings() {
        for brand in Embedded::ALL {
            for dark in [false, true] {
                let t = UiTheme::embedded(brand).tokens(dark);
                let (ground, glow) = (channels(t.kit.c.bg_base), channels(t.effects.glow));
                let apart = ground
                    .iter()
                    .zip(glow)
                    .map(|(g, a)| (g - a).abs())
                    .fold(0.0, f32::max);
                let steps = apart * t.effects.halo_strength;
                let longest = halo_radii(t)[0];
                assert!(
                    longest / steps <= WIDEST_STEP,
                    "{} dark={dark}: {longest} pt over {steps} steps",
                    brand.id()
                );
            }
        }
    }
}
