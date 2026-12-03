//! The words in French.

use super::TableWords;

#[must_use]
pub(super) const fn text(key: TableWords) -> &'static str {
    match key {
        TableWords::Select => "Sélectionner",
        TableWords::SelectAll => "Sélectionner toutes les lignes",
        TableWords::Ascending => "tri croissant",
        TableWords::Descending => "tri décroissant",
        TableWords::Empty => "Rien ici pour l'instant",
    }
}
