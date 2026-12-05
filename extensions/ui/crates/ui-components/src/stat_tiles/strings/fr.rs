//! The words in French.

use super::StatTilesWords;

#[must_use]
pub(super) const fn text(key: StatTilesWords) -> &'static str {
    match key {
        StatTilesWords::Better => "mieux",
        StatTilesWords::Worse => "moins bien",
    }
}
