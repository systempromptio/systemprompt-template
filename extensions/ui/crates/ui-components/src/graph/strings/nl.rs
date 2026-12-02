//! The words in Dutch.

use super::GraphWords;

#[must_use]
pub(super) const fn text(key: GraphWords) -> &'static str {
    match key {
        GraphWords::Empty => "Nog geen verbanden om te tekenen",
        GraphWords::Zoom => "Zoom",
        GraphWords::ZoomIn => "Inzoomen",
        GraphWords::ZoomOut => "Uitzoomen",
        GraphWords::Reset => "Weergave herstellen",
    }
}
