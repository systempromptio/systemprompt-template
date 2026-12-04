//! Whether each item carries the list's own move menu.

use super::DragList;

impl<S: 'static> DragList<S> {
    // Why: a caller whose items already carry a row menu puts the moves in
    // it and turns this one off, so a row shows one overflow button; Alt
    // with an arrow still moves the focused item.
    #[must_use]
    pub const fn move_menu(mut self, shown: bool) -> Self {
        self.move_menu = shown;
        self
    }
}
