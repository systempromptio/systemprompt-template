//! The words in Dutch.

use super::ImageWords;

#[must_use]
pub(super) const fn text(key: ImageWords) -> &'static str {
    match key {
        ImageWords::Loading => "Afbeelding laden",
        ImageWords::Failed => "De afbeelding kon niet worden geladen",
        ImageWords::Withheld => "Afbeeldingen worden hier nog niet getoond",
    }
}
