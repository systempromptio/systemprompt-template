//! The words in English.

use super::SnippetWords;

#[must_use]
pub const fn text(key: SnippetWords) -> &'static str {
    match key {
        SnippetWords::Empty => "No preview for this document",
    }
}
