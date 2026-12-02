//! The multiselect's words in Spanish.

use super::MultiWords;

#[must_use]
pub(super) const fn text(key: MultiWords) -> &'static str {
    match key {
        MultiWords::AllNote => "Todos, incluidos los que se añadan más adelante",
        MultiWords::Empty => "Todavía no hay nada para elegir.",
    }
}
