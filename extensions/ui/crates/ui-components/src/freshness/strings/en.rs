//! The words in English.

use super::FreshnessWords;

#[must_use]
pub(super) const fn text(key: FreshnessWords) -> &'static str {
    match key {
        FreshnessWords::Never => "Not loaded yet",
        FreshnessWords::DataFrom => "Data from {{time}}",
        FreshnessWords::Stale => "Out of date",
        FreshnessWords::StaleFrom => "Data from {{time}}, out of date",
        FreshnessWords::Refreshing => "Refreshing",
        FreshnessWords::RefreshingFrom => "Refreshing, data from {{time}}",
        FreshnessWords::Failed => "Refresh failed",
        FreshnessWords::FailedFrom => "Refresh failed, data from {{time}}",
        FreshnessWords::Withheld => "Live data is not available here",
        FreshnessWords::Refresh => "Refresh",
    }
}
