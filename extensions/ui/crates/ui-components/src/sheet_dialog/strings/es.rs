//! The sheet dialog's words in Spanish.

use super::SheetWords;

#[must_use]
pub(super) const fn text(key: SheetWords) -> &'static str {
    match key {
        SheetWords::Close => "Cerrar",
        SheetWords::DiscardTitle => "¿Descartar cambios?",
        SheetWords::DiscardText => "Se perderá lo que has cambiado aquí.",
        SheetWords::Discard => "Descartar",
        SheetWords::Keep => "Seguir editando",
    }
}
