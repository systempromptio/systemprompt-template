//! The toolbar's words in Dutch.

use super::ToolbarWords;

#[must_use]
pub(super) const fn text(key: ToolbarWords) -> &'static str {
    match key {
        ToolbarWords::MoreTools => "Meer gereedschap",
    }
}
