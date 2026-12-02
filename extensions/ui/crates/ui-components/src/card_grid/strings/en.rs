//! The words in English.

use super::GridWords;

#[must_use]
pub(super) const fn text(key: GridWords) -> &'static str {
    match key {
        GridWords::Empty => "No items here yet",
        GridWords::Loading => "Loading items",
    }
}
