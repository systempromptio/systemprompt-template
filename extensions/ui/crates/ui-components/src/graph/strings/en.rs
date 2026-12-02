//! The words in English.

use super::GraphWords;

#[must_use]
pub(super) const fn text(key: GraphWords) -> &'static str {
    match key {
        GraphWords::Empty => "No connections to draw yet",
        GraphWords::Zoom => "Zoom",
        GraphWords::ZoomIn => "Zoom in",
        GraphWords::ZoomOut => "Zoom out",
        GraphWords::Reset => "Reset the view",
    }
}
