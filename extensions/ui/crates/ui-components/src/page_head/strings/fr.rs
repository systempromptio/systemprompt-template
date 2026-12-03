//! The page head's and workspace bar's words in French.

use super::PageHeadWords;

#[must_use]
pub(super) const fn text(key: PageHeadWords) -> &'static str {
    match key {
        PageHeadWords::Back => "Retour",
        PageHeadWords::MoreActions => "Plus d'actions",
        PageHeadWords::Status => "État",
    }
}
