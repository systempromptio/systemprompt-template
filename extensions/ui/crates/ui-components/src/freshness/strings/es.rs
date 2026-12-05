//! The words in Spanish.

use super::FreshnessWords;

#[must_use]
pub(super) const fn text(key: FreshnessWords) -> &'static str {
    match key {
        FreshnessWords::Never => "Aún sin cargar",
        FreshnessWords::DataFrom => "Datos de {{time}}",
        FreshnessWords::Stale => "Desactualizado",
        FreshnessWords::StaleFrom => "Datos de {{time}}, desactualizados",
        FreshnessWords::Refreshing => "Actualizando",
        FreshnessWords::RefreshingFrom => "Actualizando, datos de {{time}}",
        FreshnessWords::Failed => "No se pudo actualizar",
        FreshnessWords::FailedFrom => "No se pudo actualizar, datos de {{time}}",
        FreshnessWords::Withheld => "Los datos en vivo no están disponibles aquí",
        FreshnessWords::Refresh => "Actualizar",
    }
}
