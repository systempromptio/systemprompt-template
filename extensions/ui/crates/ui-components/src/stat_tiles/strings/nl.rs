//! The words in Dutch.

use super::StatTilesWords;

#[must_use]
pub(super) const fn text(key: StatTilesWords) -> &'static str {
    match key {
        StatTilesWords::Better => "beter",
        StatTilesWords::Worse => "slechter",
    }
}
