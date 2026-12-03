//! The code block's words in French.

use super::CodeWords;

#[must_use]
pub(super) const fn text(key: CodeWords) -> &'static str {
    match key {
        CodeWords::Code => "Code",
        CodeWords::CodeIn => "Code {{lang}}",
        CodeWords::Copy => "Copier le code",
        CodeWords::Copied => "Copié",
    }
}
