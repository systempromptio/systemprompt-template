//! The pie: one wedge per positive value, clockwise from twelve o'clock.
//! Rune's shapes have no arc, so each wedge's rim is cubic Bezier segments
//! of at most a quarter turn, whose control points sit 4/3 tan(a/4) of the
//! radius along the tangents, within 0.03 percent of a true circle.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::theme::rune::{Color, El, Path, Shape, canvas_with};

// Why: a quarter turn, the longest arc one cubic segment draws true.
const SEGMENT: f32 = FRAC_PI_2;

// Why: each wedge's start and end angle in radians, clockwise from twelve
// o'clock; a value of zero or less, or not finite, draws no wedge.
#[must_use]
pub fn angles(values: &[f64]) -> Vec<Option<(f32, f32)>> {
    let total: f64 = values.iter().filter(|v| v.is_finite() && **v > 0.0).sum();
    let mut at = -FRAC_PI_2;
    values
        .iter()
        .map(|v| {
            if total <= 0.0 || !v.is_finite() || *v <= 0.0 {
                return None;
            }
            let sweep = (*v / total) as f32 * TAU;
            let span = (at, at + sweep);
            at += sweep;
            Some(span)
        })
        .collect()
}

fn on_rim(center: [f32; 2], r: f32, a: f32) -> [f32; 2] {
    [r.mul_add(a.cos(), center[0]), r.mul_add(a.sin(), center[1])]
}

#[must_use]
pub fn wedge(center: [f32; 2], r: f32, (from, to): (f32, f32)) -> Path {
    let mut path = Path::new().move_to(center).line_to(on_rim(center, r, from));
    let parts = ((to - from) / SEGMENT).ceil().max(1.0);
    let step = (to - from) / parts;
    let k = 4.0 / 3.0 * (step / 4.0).tan() * r;
    let mut a = from;
    for _ in 0..parts as usize {
        let b = a + step;
        let (p0, p3) = (on_rim(center, r, a), on_rim(center, r, b));
        let c1 = [k.mul_add(-a.sin(), p0[0]), k.mul_add(a.cos(), p0[1])];
        let c2 = [k.mul_add(b.sin(), p3[0]), k.mul_add(-b.cos(), p3[1])];
        path = path.cubic_to(c1, c2, p3);
        a = b;
    }
    path.close()
}

pub(super) fn view(
    key: &str,
    (values, colors): (Vec<f64>, Vec<Color>),
    summary: String,
    height: f32,
) -> El {
    let spans = angles(&values);
    canvas_with(move |[w, h], _| {
        let center = [w / 2.0, h / 2.0];
        let r = w.min(h) / 2.0;
        spans
            .iter()
            .zip(colors.iter())
            .fold(Shape::new(), |shape, (span, color)| match span {
                Some(span) => shape.fill_path(&wedge(center, r, *span), *color),
                None => shape,
            })
    })
    .key(format!("{key}-plot"))
    .label(summary)
    .w_full()
    .h(height)
}
