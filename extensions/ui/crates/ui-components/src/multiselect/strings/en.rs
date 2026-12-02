//! The multiselect's words in English.

use super::MultiWords;

#[must_use]
pub(super) const fn text(key: MultiWords) -> &'static str {
    match key {
        MultiWords::AllNote => "All of them, including any added later",
        MultiWords::Empty => "Nothing to choose from yet.",
    }
}
