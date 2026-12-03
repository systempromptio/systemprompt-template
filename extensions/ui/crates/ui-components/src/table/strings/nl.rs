//! The words in Dutch.

use super::TableWords;

#[must_use]
pub(super) const fn text(key: TableWords) -> &'static str {
    match key {
        TableWords::Select => "Selecteer",
        TableWords::SelectAll => "Selecteer alle rijen",
        TableWords::Ascending => "oplopend gesorteerd",
        TableWords::Descending => "aflopend gesorteerd",
        TableWords::Empty => "Hier staat nog niets",
    }
}
