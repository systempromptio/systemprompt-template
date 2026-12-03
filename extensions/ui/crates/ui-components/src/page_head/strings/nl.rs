//! The page head's and workspace bar's words in Dutch.

use super::PageHeadWords;

#[must_use]
pub(super) const fn text(key: PageHeadWords) -> &'static str {
    match key {
        PageHeadWords::Back => "Terug",
        PageHeadWords::MoreActions => "Meer acties",
        PageHeadWords::Status => "Status",
    }
}
