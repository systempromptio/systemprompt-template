//! The toolbar's words in Spanish.

use super::ToolbarWords;

#[must_use]
pub(super) const fn text(key: ToolbarWords) -> &'static str {
    match key {
        ToolbarWords::MoreTools => "Más herramientas",
    }
}
