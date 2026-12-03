//! The diff view's words in French.

use super::DiffWords;

#[must_use]
pub(super) const fn text(key: DiffWords) -> &'static str {
    match key {
        DiffWords::Collapse => "Réduire le fichier",
        DiffWords::Expand => "Développer le fichier",
        DiffWords::Added => "Ajouté",
        DiffWords::Deleted => "Supprimé",
        DiffWords::Renamed => "Renommé",
        DiffWords::Copied => "Copié",
    }
}
