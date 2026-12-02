//! The words in Dutch.

use super::DragWords;

#[must_use]
pub(super) const fn text(key: DragWords) -> &'static str {
    match key {
        DragWords::MoveMenu => "{{item}} verplaatsen",
        DragWords::MoveUp => "Omhoog",
        DragWords::MoveDown => "Omlaag",
        DragWords::MoveLeft => "Naar links",
        DragWords::MoveRight => "Naar rechts",
        DragWords::MoveFirst => "Naar het begin",
        DragWords::MoveLast => "Naar het einde",
        DragWords::Hint => "Alt met een pijl verplaatst het",
        DragWords::Empty => "Nog niets om te ordenen",
    }
}
