//! The words in Dutch.

use super::GridWords;

#[must_use]
pub(super) const fn text(key: GridWords) -> &'static str {
    match key {
        GridWords::Empty => "Hier staat nog niets",
        GridWords::Loading => "Items laden",
    }
}
