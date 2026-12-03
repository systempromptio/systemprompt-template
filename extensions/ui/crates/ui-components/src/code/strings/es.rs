//! The code block's words in Spanish.

use super::CodeWords;

#[must_use]
pub(super) const fn text(key: CodeWords) -> &'static str {
    match key {
        CodeWords::Code => "Código",
        CodeWords::CodeIn => "Código {{lang}}",
        CodeWords::Copy => "Copiar código",
        CodeWords::Copied => "Copiado",
    }
}
