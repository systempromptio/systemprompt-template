//! The words in Spanish.

use super::GridWords;

#[must_use]
pub const fn text(key: GridWords) -> &'static str {
    match key {
        GridWords::Empty => "Todavía no hay nada aquí",
        GridWords::Loading => "Cargando elementos",
    }
}
