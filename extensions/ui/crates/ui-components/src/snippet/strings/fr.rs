//! The words in French.

use super::SnippetWords;

#[must_use]
pub const fn text(key: SnippetWords) -> &'static str {
    match key {
        SnippetWords::Empty => "Aucun aperçu pour ce document",
    }
}
