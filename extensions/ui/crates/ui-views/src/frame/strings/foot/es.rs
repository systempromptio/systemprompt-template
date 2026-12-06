//! The sidebar foot's words in Spanish.

use super::FootWords;

#[must_use]
pub(super) const fn text(key: FootWords) -> &'static str {
    match key {
        FootWords::StatusPill => "Pie de la barra lateral",
        FootWords::Install => "Instalar actualización",
        FootWords::Downloading => "Descargando actualización",
        FootWords::Connected => "Conectado",
        FootWords::Canary => "Canary",
        FootWords::Dev => "Desarrollo",
        FootWords::PreviewWithheld => {
            "El simulador de estado solo está en las versiones dev y canary"
        },
    }
}
