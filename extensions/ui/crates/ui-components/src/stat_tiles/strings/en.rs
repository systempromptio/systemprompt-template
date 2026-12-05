//! The words in English.

use super::StatTilesWords;

#[must_use]
pub(super) const fn text(key: StatTilesWords) -> &'static str {
    match key {
        StatTilesWords::Better => "better",
        StatTilesWords::Worse => "worse",
    }
}
