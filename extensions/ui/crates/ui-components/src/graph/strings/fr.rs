//! The words in French.

use super::GraphWords;

#[must_use]
pub(super) const fn text(key: GraphWords) -> &'static str {
    match key {
        GraphWords::Empty => "Aucun lien à dessiner pour l'instant",
        GraphWords::Zoom => "Zoom",
        GraphWords::ZoomIn => "Zoom avant",
        GraphWords::ZoomOut => "Zoom arrière",
        GraphWords::Reset => "Réinitialiser la vue",
    }
}
