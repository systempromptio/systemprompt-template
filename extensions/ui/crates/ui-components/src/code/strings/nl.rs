//! The code block's words in Dutch.

use super::CodeWords;

#[must_use]
pub(super) const fn text(key: CodeWords) -> &'static str {
    match key {
        CodeWords::Code => "Code",
        CodeWords::CodeIn => "{{lang}}-code",
        CodeWords::Copy => "Code kopiëren",
        CodeWords::Copied => "Gekopieerd",
    }
}
