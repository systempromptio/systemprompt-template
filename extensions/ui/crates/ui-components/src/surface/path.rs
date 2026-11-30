//! A rounded outline with per-corner radii as a vector path, for marks drawn
//! at a known size (the brand mark, whose notch is the brand's), where a
//! box's own corners do not apply.

use crate::feedback::Tone;
use crate::theme::Tokens;
use crate::theme::rune::{El, LineCap, Path, Shape, canvas};

// Why: the brand asset's own grid (storage/files/images/icon.svg is drawn on
// a 32 unit square); the theme's brand-mark corners are on the same grid.
const MARK_GRID: f32 = 32.0;
// Why: the icon's strokes on that grid: the chevron's three points, the
// slash's two, and the stroke width, traced from icon.svg.
const CHEVRON: [[f32; 2]; 3] = [[14.0, 10.0], [8.0, 16.0], [14.0, 22.0]];
const SLASH: [[f32; 2]; 2] = [[24.0, 10.0], [18.0, 22.0]];
const STROKE: f32 = 2.5;
// Why: the sizes the mark is drawn at, in points.
pub const MARK_SIZES: [f32; 5] = [16.0, 20.0, 24.0, 32.0, 48.0];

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

// Why: The product's mark, traced from the brand icon: the notched tile in
// the accent with the code chevron and slash in the ink that reads on it.
// The tile's corners are the theme's brand-mark shape on the icon's grid,
// scaled with the side, so the notch reads the same at 16 as at 48. Hidden
// from readers as decoration; the product name beside it is the label.
#[must_use]
pub fn brand_mark(t: &Tokens, key: impl Into<String>, side: f32) -> El {
    let unit = side / MARK_GRID;
    let radii = t.shapes.brand_mark.map(|r| r * unit);
    let tone = Tone::Accent.colors(t);
    let at = |p: [f32; 2]| [p[0] * unit, p[1] * unit];
    let chevron = Path::new()
        .move_to(at(CHEVRON[0]))
        .line_to(at(CHEVRON[1]))
        .line_to(at(CHEVRON[2]));
    let slash = Path::new().move_to(at(SLASH[0])).line_to(at(SLASH[1]));
    let width = STROKE * unit;
    let shape = Shape::new()
        .fill_path(&notch_path(side, side, radii), tone.solid)
        .stroke_path(&chevron, width, LineCap::Round, tone.on_solid)
        .stroke_path(&slash, width, LineCap::Round, tone.on_solid);
    canvas(shape).key(key.into()).size(side, side).a11y_hidden()
}
