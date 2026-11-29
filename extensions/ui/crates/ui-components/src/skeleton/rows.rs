//! Skeleton rows in the exact geometry of the rows they stand in for: the
//! same frame, insets and line heights, so swapping a skeleton for its loaded
//! row moves nothing on screen.

use crate::indicators::pulse;
use crate::list_row::{copy_column, frame};
use crate::theme::Tokens;
use crate::theme::rune::{El, col, el, row};

/// Which real row a skeleton row copies: a [`crate::list_row::ListRow`]
/// with a title only, with a title and a subtitle, or tall
/// (`ListRow::tall`) with both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RowKind {
    #[default]
    ListRow,
    ListRowSubtitled,
    ListRowTall,
}

impl RowKind {
    const fn tall(self) -> bool {
        matches!(self, Self::ListRowTall)
    }

    const fn subtitled(self) -> bool {
        !matches!(self, Self::ListRow)
    }
}

// Why: One placeholder row. `leading` is the side of the real row's leading
// element (an avatar, an icon), when it has one.
#[must_use]
pub fn skeleton_row(t: &Tokens, key: impl Into<String>, kind: RowKind, leading: Option<f32>) -> El {
    let k = &t.kit;
    let bar = |key: &str, height: f32| {
        el().key(key.to_owned())
            .h(height)
            .radius(k.radius.sm)
            .fill(k.c.layer_02)
    };
    // Why: the title bar spans two thirds of the copy column and the
    // subtitle a third, so the placeholder reads as text of uneven length.
    let line = |key: &str, height: f32, share: f32| {
        row()
            .w_full()
            .child(bar(key, height).grow(share))
            .child(el().grow(1.0))
    };
    let mut copy = copy_column(t).child(line("title", k.ty.ui.line_height, 2.0));
    if kind.subtitled() {
        copy = copy.child(line("subtitle", k.ty.small.line_height, 0.5));
    }
    let mut root = frame(t, key.into(), kind.tall()).a11y_hidden();
    if let Some(side) = leading {
        root = root.child(
            el().key("leading")
                .size(side, side)
                .radius(k.radius.sm)
                .fill(k.c.layer_02),
        );
    }
    root.child(copy)
}

// Why: A busy list of `count` placeholder rows, named by the caller, pulsing on
// the theme's loop (held still under reduced motion).
#[must_use]
pub fn skeleton_list(
    t: &Tokens,
    key: impl Into<String>,
    label: impl Into<String>,
    kind: RowKind,
    count: usize,
) -> El {
    col()
        .key(key.into())
        .role("status")
        .label(label.into())
        .busy(true)
        .w_full()
        .children((0..count).map(|i| skeleton_row(t, format!("row-{i}"), kind, None)))
        .looping(pulse(t))
}
