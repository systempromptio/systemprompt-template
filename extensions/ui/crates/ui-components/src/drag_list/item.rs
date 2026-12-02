//! The item a reorderable list holds.

use crate::theme::rune::El;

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
