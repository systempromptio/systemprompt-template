//! The words in Spanish.

use super::TableWords;

#[must_use]
pub(super) const fn text(key: TableWords) -> &'static str {
    match key {
        TableWords::Select => "Seleccionar",
        TableWords::SelectAll => "Seleccionar todas las filas",
        TableWords::Ascending => "orden ascendente",
        TableWords::Descending => "orden descendente",
        TableWords::Empty => "Todavía no hay nada aquí",
    }
}
