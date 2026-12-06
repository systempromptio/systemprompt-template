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
        FootWords::SignInAgain => "Vuelve a iniciar sesión",
        FootWords::Expiring => "La sesión termina pronto",
        FootWords::Unreachable => "Instancia no disponible",
        FootWords::PreviewCommand => "Previsualizar estado",
        FootWords::PreviewNow => "Vista previa del estado: {{name}}",
        FootWords::PreviewOff => "Vista previa desactivada: vuelve el estado real",
        FootWords::PreviewSimulated => "Un estado simulado: pulsarlo no hace nada",
        FootWords::StateAccount => "la cuenta necesita atención",
        FootWords::StateInstall => "actualización lista para instalar",
        FootWords::StateDownloading => "descargando actualización",
        FootWords::StateConnected => "conectado",
        FootWords::StateQuiet => "nada que contar",
    }
}
