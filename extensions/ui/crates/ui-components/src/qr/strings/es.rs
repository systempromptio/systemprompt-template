//! The words in Spanish.

use super::QrWords;

#[must_use]
pub(super) const fn text(key: QrWords) -> &'static str {
    match key {
        QrWords::Label => "Código QR",
        QrWords::TooLong => "Este código contiene demasiado para dibujarlo como código QR",
    }
}
