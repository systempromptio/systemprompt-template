//! The words in French.

use super::DragWords;

#[must_use]
pub(super) const fn text(key: DragWords) -> &'static str {
    match key {
        DragWords::MoveMenu => "Déplacer {{item}}",
        DragWords::MoveUp => "Monter",
        DragWords::MoveDown => "Descendre",
        DragWords::MoveLeft => "Déplacer à gauche",
        DragWords::MoveRight => "Déplacer à droite",
        DragWords::MoveFirst => "Placer au début",
        DragWords::MoveLast => "Placer à la fin",
        DragWords::Hint => "Alt avec une flèche le déplace",
        DragWords::Empty => "Rien à ranger pour l'instant",
    }
}
