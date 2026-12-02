//! The multiselect's words in French.

use super::MultiWords;

#[must_use]
pub(super) const fn text(key: MultiWords) -> &'static str {
    match key {
        MultiWords::AllNote => "Tous, y compris ceux ajoutés plus tard",
        MultiWords::Empty => "Rien à choisir pour le moment.",
    }
}
