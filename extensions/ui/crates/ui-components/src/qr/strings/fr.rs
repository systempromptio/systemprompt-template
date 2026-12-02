//! The words in French.

use super::QrWords;

#[must_use]
pub(super) const fn text(key: QrWords) -> &'static str {
    match key {
        QrWords::Label => "Code QR",
        QrWords::TooLong => "Ce code contient trop de données pour être dessiné en code QR",
    }
}
