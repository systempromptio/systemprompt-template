//! The page head's and workspace bar's words in Spanish.

use super::PageHeadWords;

#[must_use]
pub(super) const fn text(key: PageHeadWords) -> &'static str {
    match key {
        PageHeadWords::Back => "Atrás",
        PageHeadWords::MoreActions => "Más acciones",
        PageHeadWords::Status => "Estado",
    }
}
