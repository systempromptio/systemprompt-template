//! The command palette's words in French.

use super::PaletteWords;

#[must_use]
pub(super) const fn text(key: PaletteWords) -> &'static str {
    match key {
        PaletteWords::Search => "Rechercher des commandes",
        PaletteWords::NoMatch => "Aucune commande ne correspond",
        PaletteWords::Run => "pour exécuter",
        PaletteWords::Move => "pour naviguer",
        PaletteWords::Close => "pour fermer",
    }
}
