//! The words in Spanish.

use super::GraphWords;

#[must_use]
pub(super) const fn text(key: GraphWords) -> &'static str {
    match key {
        GraphWords::Empty => "Todavía no hay conexiones que dibujar",
        GraphWords::Zoom => "Zoom",
        GraphWords::ZoomIn => "Acercar",
        GraphWords::ZoomOut => "Alejar",
        GraphWords::Reset => "Restablecer la vista",
    }
}
