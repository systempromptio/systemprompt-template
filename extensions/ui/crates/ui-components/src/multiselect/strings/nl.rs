//! The multiselect's words in Dutch.

use super::MultiWords;

#[must_use]
pub(super) const fn text(key: MultiWords) -> &'static str {
    match key {
        MultiWords::AllNote => "Allemaal, ook wat later wordt toegevoegd",
        MultiWords::Empty => "Er is nog niets om te kiezen.",
    }
}
