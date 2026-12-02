//! The words in English.

use super::DragWords;

#[must_use]
pub(super) const fn text(key: DragWords) -> &'static str {
    match key {
        DragWords::MoveMenu => "Move {{item}}",
        DragWords::MoveUp => "Move up",
        DragWords::MoveDown => "Move down",
        DragWords::MoveLeft => "Move left",
        DragWords::MoveRight => "Move right",
        DragWords::MoveFirst => "Move to the start",
        DragWords::MoveLast => "Move to the end",
        DragWords::Hint => "Alt with an arrow moves it",
        DragWords::Empty => "Nothing to arrange yet",
    }
}
