//! The words in English.

use super::TableWords;

#[must_use]
pub(super) const fn text(key: TableWords) -> &'static str {
    match key {
        TableWords::Select => "Select",
        TableWords::SelectAll => "Select all rows",
        TableWords::Ascending => "sorted ascending",
        TableWords::Descending => "sorted descending",
        TableWords::Empty => "Nothing here yet",
    }
}
