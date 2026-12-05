//! The words in French.

use super::ImageWords;

#[must_use]
pub(super) const fn text(key: ImageWords) -> &'static str {
    match key {
        ImageWords::Loading => "Image en cours de chargement",
        ImageWords::Failed => "L'image n'a pas pu être chargée",
        ImageWords::Withheld => "Les images ne sont pas encore affichées ici",
    }
}
