//! The words in Spanish.

use super::DragWords;

#[must_use]
pub(super) const fn text(key: DragWords) -> &'static str {
    match key {
        DragWords::MoveMenu => "Mover {{item}}",
        DragWords::MoveUp => "Subir",
        DragWords::MoveDown => "Bajar",
        DragWords::MoveLeft => "Mover a la izquierda",
        DragWords::MoveRight => "Mover a la derecha",
        DragWords::MoveFirst => "Mover al principio",
        DragWords::MoveLast => "Mover al final",
        DragWords::Hint => "Alt con una flecha lo mueve",
        DragWords::Empty => "Todavía no hay nada que ordenar",
    }
}
