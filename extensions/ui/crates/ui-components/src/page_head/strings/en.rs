//! The page head's and workspace bar's words in English.

use super::PageHeadWords;

#[must_use]
pub(super) const fn text(key: PageHeadWords) -> &'static str {
    match key {
        PageHeadWords::Back => "Back",
        PageHeadWords::MoreActions => "More actions",
        PageHeadWords::Status => "Status",
    }
}
