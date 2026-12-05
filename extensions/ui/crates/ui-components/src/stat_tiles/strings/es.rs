//! The words in Spanish.

use super::StatTilesWords;

#[must_use]
pub(super) const fn text(key: StatTilesWords) -> &'static str {
    match key {
        StatTilesWords::Better => "mejor",
        StatTilesWords::Worse => "peor",
    }
}
