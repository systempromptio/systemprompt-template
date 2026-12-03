//! The split layout's words in Dutch.

use super::SplitWords;

#[must_use]
pub(super) const fn text(key: SplitWords) -> &'static str {
    match key {
        SplitWords::Sidebar => "Zijbalk",
        SplitWords::Inspector => "Inspector",
        SplitWords::ResizeSidebar => "Grootte van de zijbalk wijzigen",
        SplitWords::ResizeInspector => "Grootte van de inspector wijzigen",
    }
}
