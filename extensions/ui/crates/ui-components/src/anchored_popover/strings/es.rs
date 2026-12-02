//! The anchored popover's words in Spanish.

use super::PopoverWords;

#[must_use]
pub(super) const fn text(key: PopoverWords) -> &'static str {
    match key {
        PopoverWords::NewComment => "Nuevo comentario",
        PopoverWords::Send => "Enviar",
        PopoverWords::ReadOnly => {
            "Puedes leer este documento y sus comentarios, pero no escribirlos."
        },
    }
}
