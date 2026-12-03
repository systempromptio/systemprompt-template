//! The toolbar's words in French.

use super::ToolbarWords;

#[must_use]
pub(super) const fn text(key: ToolbarWords) -> &'static str {
    match key {
        ToolbarWords::MoreTools => "Plus d'outils",
    }
}
