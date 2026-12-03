//! The split layout's words in French.

use super::SplitWords;

#[must_use]
pub(super) const fn text(key: SplitWords) -> &'static str {
    match key {
        SplitWords::Sidebar => "Barre latérale",
        SplitWords::Inspector => "Inspecteur",
        SplitWords::ResizeSidebar => "Redimensionner la barre latérale",
        SplitWords::ResizeInspector => "Redimensionner l'inspecteur",
    }
}
