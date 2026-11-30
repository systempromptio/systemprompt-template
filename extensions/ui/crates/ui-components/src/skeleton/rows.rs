//! Skeleton rows in the exact geometry of the rows they stand in for: the
//! same frame, insets and line heights, so swapping a skeleton for its loaded
//! row moves nothing on screen. Each bar is the height of the text it stands
//! for, centred in that text's line, so the bars of one row never touch.

use super::{bar, placeholder};
use crate::list_row::{copy_column, frame};
use crate::theme::Tokens;
use crate::theme::rune::{El, TextStyle, col, el, row};

/// Which real row a skeleton row copies: a [`crate::list_row::ListRow`]
/// with a title only, with a title and a subtitle, or tall
/// (`ListRow::tall`) with both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RowKind {
    #[default]
    Title,
    Subtitled,
    Tall,
}

impl RowKind {
    const fn tall(self) -> bool {
        matches!(self, Self::Tall)
    }

    const fn subtitled(self) -> bool {
        !matches!(self, Self::Title)
    }
}

// Why: One text line of a placeholder: a box the line's height holding a bar
// the font's size tall, spanning `share` of the copy column (two thirds for
// a title, a third for a subtitle) so the placeholder reads as text of
// uneven length.
fn line(t: &Tokens, key: &str, font: TextStyle, share: f32) -> El {
    row()
        .w_full()
        .h(font.line_height)
        .center_y()
        .child(bar(t, key, font.size, super::fill(t)).grow(share))
        .child(el().grow(1.0))
}

// Why: One placeholder row. `leading` is the side of the real row's leading
// element (an avatar, an icon), when it has one.
#[must_use]
pub fn skeleton_row(t: &Tokens, key: impl Into<String>, kind: RowKind, leading: Option<f32>) -> El {
    let k = &t.kit;
    let mut copy = copy_column(t).child(line(t, "title", k.ty.ui, TITLE_SHARE));
    if kind.subtitled() {
        copy = copy.child(line(t, "subtitle", k.ty.small, SUBTITLE_SHARE));
    }
    let mut root = frame(t, key.into(), kind.tall()).a11y_hidden();
    if let Some(side) = leading {
        root = root.child(bar(t, "leading", side, super::fill(t)).w(side));
    }
    root.child(copy)
}

// Why: the title bar's grow factor against the empty remainder's one: two
// thirds of the column; the subtitle's, a third.
const TITLE_SHARE: f32 = 2.0;
const SUBTITLE_SHARE: f32 = 0.5;

// Why: A busy list of `count` placeholder rows, named by the caller.
#[must_use]
pub fn skeleton_list(
    t: &Tokens,
    key: impl Into<String>,
    label: impl Into<String>,
    kind: RowKind,
    count: usize,
) -> El {
    placeholder(
        t,
        col()
            .key(key.into())
            .label(label.into())
            .w_full()
            .children((0..count).map(|i| skeleton_row(t, format!("row-{i}"), kind, None))),
    )
}
