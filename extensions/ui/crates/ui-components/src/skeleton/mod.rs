//! A loading placeholder: bars in the shape of the content to come, in the
//! placeholder fill, the whole placeholder breathing on the kit's slow pulse
//! and busy in the tree. Nothing travels; Rune holds the pulse still under
//! reduced motion.

mod rows;

pub use rows::{RowKind, skeleton_list, skeleton_row};

use crate::contrast;
use crate::theme::Tokens;
use crate::theme::rune::{Color, El, col, el};

/// A busy placeholder of `lines` text lines, named by the caller.
pub struct Skeleton {
    key: String,
    label: String,
    lines: usize,
    over: Option<Color>,
}

impl Skeleton {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            lines: 1,
            over: None,
        }
    }

    // Why: the container the bars sit on (a card, an overlay panel), when it
    // is not the page, so the fill is chosen to stand off that surface.
    #[must_use]
    pub const fn over(mut self, container: Color) -> Self {
        self.over = Some(container);
        self
    }

    #[must_use]
    pub const fn lines(mut self, lines: usize) -> Self {
        self.lines = lines;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let ty = t.kit.ty.ui;
        let under = fill_on(t, self.over.unwrap_or(t.kit.c.page));
        let line = |i: usize| {
            el().w_full()
                .h(ty.line_height)
                .center_y()
                .child(bar(t, &format!("line-{i}"), ty.size, under).w_full())
        };
        placeholder(
            t,
            col()
                .key(self.key)
                .label(self.label)
                .w_full()
                .gap(t.layout.space.xs)
                .children((0..self.lines.max(1)).map(line)),
        )
    }
}

// Why: The placeholder fill on the page.
#[must_use]
pub fn fill(t: &Tokens) -> Color {
    fill_on(t, t.kit.c.page)
}

// Why: The placeholder fill on `container`: the first of the layers, then
// the edges, that stands off it by the placeholder ratio. A dark overlay
// panel is lighter than every layer below it, so the layers alone left the
// bars all but invisible there.
#[must_use]
pub fn fill_on(t: &Tokens, container: Color) -> Color {
    let c = &t.kit.c;
    contrast::first_reaching(
        &[
            c.layer_02,
            c.layer_03,
            c.border_muted,
            c.border_base,
            c.border_strong,
        ],
        container,
        contrast::PLACEHOLDER,
    )
}

// Why: One bar `height` tall in the placeholder fill.
pub(crate) fn bar(t: &Tokens, key: &str, height: f32, under: Color) -> El {
    el().key(key.to_owned())
        .h(height)
        .radius(t.kit.radius.sm)
        .fill(under)
        .a11y_hidden()
}

// Why: a placeholder is one busy status to a reader, its bars decoration,
// and one running indicator: the whole of it pulses, not each bar.
fn placeholder(t: &Tokens, el: El) -> El {
    el.role("status").busy(true).looping(crate::indicators::pulse(t))
}
