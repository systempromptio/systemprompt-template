//! The split layout's words in English.

use super::SplitWords;

#[must_use]
pub(super) const fn text(key: SplitWords) -> &'static str {
    match key {
        SplitWords::Sidebar => "Sidebar",
        SplitWords::Inspector => "Inspector",
        SplitWords::ResizeSidebar => "Resize sidebar",
        SplitWords::ResizeInspector => "Resize inspector",
    }
}
