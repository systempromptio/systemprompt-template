//! The item a reorderable list holds.

use super::Axis;
use crate::theme::Tokens;
use crate::theme::rune::{El, el};

/// One item: a stable id, the name a reader and the move menu use, and
/// what it draws.
pub struct DragItem {
    pub id: String,
    pub label: String,
    pub body: El,
}

impl std::fmt::Debug for DragItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DragItem")
            .field("id", &self.id)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

// Why: the line where a held item will land, in the focus colour and
// the focus ring's width, across the list's cross axis.
pub(super) fn indicator(t: &Tokens, key: &str, axis: Axis) -> El {
    let width = crate::focus::width(t);
    let line = el()
        .key(format!("{key}-drop"))
        .fill(crate::focus::color(t))
        .radius(t.layout.radius_full)
        .a11y_hidden();
    match axis {
        Axis::Vertical => line.w_full().h(width),
        Axis::Horizontal => line.h_full().w(width),
    }
}
