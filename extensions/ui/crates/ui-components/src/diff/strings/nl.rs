//! The diff view's words in Dutch.

use super::DiffWords;

#[must_use]
pub(super) const fn text(key: DiffWords) -> &'static str {
    match key {
        DiffWords::Collapse => "Bestand samenvouwen",
        DiffWords::Expand => "Bestand uitvouwen",
        DiffWords::Added => "Toegevoegd",
        DiffWords::Deleted => "Verwijderd",
        DiffWords::Renamed => "Hernoemd",
        DiffWords::Copied => "Gekopieerd",
    }
}
