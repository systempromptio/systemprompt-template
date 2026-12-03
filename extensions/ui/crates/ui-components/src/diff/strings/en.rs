//! The diff view's words in English.

use super::DiffWords;

#[must_use]
pub(super) const fn text(key: DiffWords) -> &'static str {
    match key {
        DiffWords::Collapse => "Collapse file",
        DiffWords::Expand => "Expand file",
        DiffWords::Added => "Added",
        DiffWords::Deleted => "Deleted",
        DiffWords::Renamed => "Renamed",
        DiffWords::Copied => "Copied",
    }
}
