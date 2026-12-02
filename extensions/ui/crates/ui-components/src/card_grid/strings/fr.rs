//! The words in French.

use super::GridWords;

#[must_use]
pub(super) const fn text(key: GridWords) -> &'static str {
    match key {
        GridWords::Empty => "Rien ici pour l'instant",
        GridWords::Loading => "Chargement des éléments",
    }
}
