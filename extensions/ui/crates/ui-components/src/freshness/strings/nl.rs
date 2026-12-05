//! The words in Dutch.

use super::FreshnessWords;

#[must_use]
pub(super) const fn text(key: FreshnessWords) -> &'static str {
    match key {
        FreshnessWords::Never => "Nog niet geladen",
        FreshnessWords::DataFrom => "Gegevens van {{time}}",
        FreshnessWords::Stale => "Verouderd",
        FreshnessWords::StaleFrom => "Gegevens van {{time}}, verouderd",
        FreshnessWords::Refreshing => "Verversen",
        FreshnessWords::RefreshingFrom => "Verversen, gegevens van {{time}}",
        FreshnessWords::Failed => "Verversen mislukt",
        FreshnessWords::FailedFrom => "Verversen mislukt, gegevens van {{time}}",
        FreshnessWords::Withheld => "Live gegevens zijn hier niet beschikbaar",
        FreshnessWords::Refresh => "Verversen",
    }
}
