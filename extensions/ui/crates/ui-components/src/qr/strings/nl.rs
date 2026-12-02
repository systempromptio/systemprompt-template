//! The words in Dutch.

use super::QrWords;

#[must_use]
pub(super) const fn text(key: QrWords) -> &'static str {
    match key {
        QrWords::Label => "QR-code",
        QrWords::TooLong => "Deze code bevat te veel om als QR-code te tekenen",
    }
}
