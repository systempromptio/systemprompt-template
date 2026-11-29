//! A loading placeholder: lines in the shape of the content to come, pulsing
//! on the theme's pulse loop, busy in the tree.

mod rows;

pub use rows::{RowKind, skeleton_list, skeleton_row};

use crate::indicators::pulse;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, el};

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
        let k = &t.kit;
        let line = |i: usize| {
            el().key(format!("line-{i}"))
                .w_full()
                .h(k.ty.ui.line_height)
                .radius(k.radius.sm)
                .fill(k.c.layer_02)
                .a11y_hidden()
        };
        col()
            .key(self.key)
            .role("status")
            .label(self.label)
            .busy(true)
            .w_full()
            .gap(t.layout.space.sm)
            .children((0..self.lines.max(1)).map(line))
            .looping(pulse(t))
    }
}
