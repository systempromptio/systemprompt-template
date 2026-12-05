//! The words in French.

use super::FreshnessWords;

#[must_use]
pub(super) const fn text(key: FreshnessWords) -> &'static str {
    match key {
        FreshnessWords::Never => "Pas encore chargé",
        FreshnessWords::DataFrom => "Données de {{time}}",
        FreshnessWords::Stale => "Périmé",
        FreshnessWords::StaleFrom => "Données de {{time}}, périmées",
        FreshnessWords::Refreshing => "Actualisation",
        FreshnessWords::RefreshingFrom => "Actualisation, données de {{time}}",
        FreshnessWords::Failed => "Échec de l'actualisation",
        FreshnessWords::FailedFrom => "Échec de l'actualisation, données de {{time}}",
        FreshnessWords::Withheld => "Les données en direct ne sont pas disponibles ici",
        FreshnessWords::Refresh => "Actualiser",
    }
}
