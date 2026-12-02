//! The words in Dutch.

use super::SnippetWords;

#[must_use]
pub const fn text(key: SnippetWords) -> &'static str {
    match key {
        SnippetWords::Empty => "Geen voorbeeld van dit document",
    }
}
