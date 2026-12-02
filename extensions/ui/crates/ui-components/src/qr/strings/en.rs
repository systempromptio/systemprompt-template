//! The words in English.

use super::QrWords;

#[must_use]
pub(super) const fn text(key: QrWords) -> &'static str {
    match key {
        QrWords::Label => "QR code",
        QrWords::TooLong => "This code holds too much to draw as a QR code",
    }
}
