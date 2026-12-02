//! The words in Spanish.

use super::SnippetWords;

#[must_use]
pub const fn text(key: SnippetWords) -> &'static str {
    match key {
        SnippetWords::Empty => "No hay vista previa de este documento",
    }
}
