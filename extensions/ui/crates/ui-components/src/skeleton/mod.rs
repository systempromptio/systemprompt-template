//! A loading placeholder: bars in the shape of the content to come, each in
//! the placeholder fill with a highlight sweeping across it on the theme's
//! loop, busy in the tree. Rune holds loops still under reduced motion, and
//! the sweep rests outside the bar, so the bars stay plain.

mod rows;

pub use rows::{RowKind, skeleton_list, skeleton_row};

use crate::contrast;
use crate::theme::Tokens;
use crate::theme::rune::{Color, Easing, El, LoopSpec, col, el};

// Why: the sweep travels from one bar width before the bar to one after it,
// in fractions of its own width (the bar's).
const FROM: [f32; 2] = [-1.0, 0.0];
const TO: [f32; 2] = [1.0, 0.0];

/// A busy placeholder of `lines` text lines, named by the caller.
pub struct Skeleton {
    key: String,
    label: String,
    lines: usize,
}

impl Skeleton {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            lines: 1,
        }
    }

    #[must_use]
    pub const fn lines(mut self, lines: usize) -> Self {
        self.lines = lines;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let ty = t.kit.ty.ui;
        let line = |i: usize| {
            el().w_full()
                .h(ty.line_height)
                .center_y()
                .child(bar(t, &format!("line-{i}"), ty.size).w_full())
        };
        placeholder(
            col()
                .key(self.key)
                .label(self.label)
                .w_full()
                .gap(t.layout.space.xs)
                .children((0..self.lines.max(1)).map(line)),
        )
    }
}

// Why: The placeholder fill: the first layer that stands off the page by the
// placeholder ratio (the light page needs the deeper layer, the dark one
// the nearer).
#[must_use]
pub fn fill(t: &Tokens) -> Color {
    let c = &t.kit.c;
    contrast::first_reaching(&[c.layer_02, c.layer_03], c.page, contrast::PLACEHOLDER)
}

// Why: the sweep's colour: a layer lighter than the bar by the same ratio.
fn sheen(t: &Tokens, under: Color) -> Color {
    let c = &t.kit.c;
    contrast::first_reaching(&[c.layer_01, c.layer_03], under, contrast::PLACEHOLDER)
}

// Why: One bar `height` tall in the placeholder fill, clipped to its corners,
// with the sweep inside it.
pub(crate) fn bar(t: &Tokens, key: &str, height: f32) -> El {
    let under = fill(t);
    let radius = t.kit.radius.sm;
    // Why: the sweep's edges fade into the bar over a large space step.
    let soft = t.layout.space.lg;
    let sweep = LoopSpec::slide(f64::from(t.motion.pulse_period), FROM, TO).easing(Easing::LINEAR);
    let highlight = el()
        .key("sheen")
        .absolute(t.layout.space.none, t.layout.space.none)
        .w_full()
        .h_full()
        .clip_fade(soft, t.layout.space.none, soft, t.layout.space.none)
        .looping(sweep)
        .child(el().w_full().h_full().fill(sheen(t, under)));
    el().key(key.to_owned())
        .h(height)
        .radius(radius)
        .clip_rounded(radius)
        .fill(under)
        .a11y_hidden()
        .child(highlight)
}

// Why: a placeholder is one busy status to a reader, its bars decoration.
fn placeholder(el: El) -> El {
    el.role("status").busy(true)
}
