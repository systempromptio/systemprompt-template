//! The words in English.

use super::ImageWords;

#[must_use]
pub(super) const fn text(key: ImageWords) -> &'static str {
    match key {
        ImageWords::Loading => "Loading image",
        ImageWords::Failed => "The image could not be loaded",
        ImageWords::Withheld => "Images are not shown here yet",
    }
}
