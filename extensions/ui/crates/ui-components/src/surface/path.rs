//! The notched outline as a vector path, for marks drawn at a known size
//! (the brand mark), where a box's own corners do not apply.

use crate::feedback::Tone;
use crate::theme::Tokens;
use crate::theme::rune::{El, Path, Shape, canvas};

use super::{Notch, corners};

// Why: the mark's side over its large corner radius.
const MARK_CORNER: f32 = 5.0;

// Why: the control point distance that makes a cubic Bezier match a
// quarter circle to within 0.03 percent of its radius.
const KAPPA: f32 = 0.552_284_8;

// Why: A rounded rectangle `w` by `h` with per-corner radii (top left, top
// right, bottom right, bottom left), each clamped to half the shorter side.
#[must_use]
pub fn notch_path(w: f32, h: f32, radii: [f32; 4]) -> Path {
    let limit = w.min(h) / 2.0;
    let [tl, tr, br, bl] = radii.map(|r| r.clamp(0.0, limit));
    let c = |r: f32| r * (1.0 - KAPPA);
    Path::new()
        .move_to([tl, 0.0])
        .line_to([w - tr, 0.0])
        .cubic_to([w - c(tr), 0.0], [w, c(tr)], [w, tr])
        .line_to([w, h - br])
        .cubic_to([w, h - c(br)], [w - c(br), h], [w - br, h])
        .line_to([bl, h])
        .cubic_to([c(bl), h], [0.0, h - c(bl)], [0.0, h - bl])
        .line_to([0.0, tl])
        .cubic_to([0.0, c(tl)], [c(tl), 0.0], [tl, 0.0])
        .close()
}

// Why: the brand mark is a square of side `side` in the notched shape,
// filled with the accent and hidden from readers as decoration. Its large
// corners are a fifth of the side, so the cut corner reads at any size; a
// radius from the scale clamps to a near circle at icon size or vanishes on a
// large mark.
#[must_use]
pub fn brand_mark(t: &Tokens, key: impl Into<String>, side: f32) -> El {
    let [_, notch, _, _] = corners(&t.kit, Notch::Small);
    let main = side / MARK_CORNER;
    let radii = [main, notch.min(main), main, main];
    let fill = Tone::Accent.colors(t).solid;
    canvas(Shape::new().fill_path(&notch_path(side, side, radii), fill))
        .key(key.into())
        .size(side, side)
        .a11y_hidden()
}
