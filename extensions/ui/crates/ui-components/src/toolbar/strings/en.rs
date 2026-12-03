//! The toolbar's words in English.

use super::ToolbarWords;

#[must_use]
pub(super) const fn text(key: ToolbarWords) -> &'static str {
    match key {
        ToolbarWords::MoreTools => "More tools",
    }
}
