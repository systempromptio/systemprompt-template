//! The command palette's words in Spanish.

use super::PaletteWords;

#[must_use]
pub(super) const fn text(key: PaletteWords) -> &'static str {
    match key {
        PaletteWords::Search => "Buscar comandos",
        PaletteWords::NoMatch => "Ningún comando coincide",
        PaletteWords::Run => "para ejecutar",
        PaletteWords::Move => "para moverte",
        PaletteWords::Close => "para cerrar",
    }
}
