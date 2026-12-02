//! The desktop update's words in Spanish.

use super::UpdateWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: UpdateWords) -> &'static str {
    match key {
        UpdateWords::CmdCheck => "Buscar actualizaciones",
        UpdateWords::CmdDownload => "Descargar la actualización",
        UpdateWords::CmdCancel => "Cancelar la descarga de la actualización",
        UpdateWords::CmdRestart => "Reiniciar para actualizar",
        UpdateWords::CmdLater => "Actualizar más tarde",
        UpdateWords::CmdNotes => "Notas de la versión",
        UpdateWords::GroupUpdates => "Actualizaciones",
        UpdateWords::Pill => "Actualizar",
        UpdateWords::Flyout => "Sincronización y actualizaciones",
        UpdateWords::SyncHeading => "Sincronización",
        UpdateWords::UpdateHeading => "Actualizaciones",
        UpdateWords::CheckNow => "Comprobar ahora",
        UpdateWords::Checking => "Buscando actualizaciones",
        UpdateWords::UpToDate => "Actualizado",
        UpdateWords::Download => "Descargar",
        UpdateWords::Cancel => "Cancelar",
        UpdateWords::Restart => "Reiniciar para actualizar",
        UpdateWords::Later => "Más tarde",
        UpdateWords::Notes => "Notas de la versión",
        UpdateWords::TryAgain => "Reintentar",
        UpdateWords::Unavailable => "Actualizaciones no disponibles",
        UpdateWords::WhatsNewDone => "Listo",
        UpdateWords::WhatsNewMute => "No volver a mostrar",
        UpdateWords::Current => "Versión {{version}}",
        UpdateWords::Available => "La versión {{version}} está disponible",
        UpdateWords::Downloading => "Descargando {{version}}",
        UpdateWords::Ready => "La versión {{version}} está lista",
        UpdateWords::Installing => "Instalando {{version}}",
        UpdateWords::Percent => "{{percent}} %",
        UpdateWords::Megabytes => "{{received}} de {{total}} MB",
        UpdateWords::Kilobytes => "{{received}} de {{total}} KB",
        UpdateWords::DownloadingTip => "Descargando {{version}}: {{percent}} %",
        UpdateWords::WhatsNew => "Novedades de {{version}}",
        UpdateWords::SettingsVersion => "Versión",
        UpdateWords::SettingsChannel => "Canal",
        UpdateWords::AutoDownload => "Descargar actualizaciones automáticamente",
        UpdateWords::AutoDownloadHelp => {
            "Las versiones nuevas se descargan en segundo plano y se instalan al reiniciar."
        },
        UpdateWords::ReleaseNotes => "Mostrar las notas de la versión tras actualizar",
        UpdateWords::ReleaseNotesHelp => {
            "Lo que cambió, mostrado una vez al abrir por primera vez una versión nueva."
        },
        UpdateWords::ActionChecking => "Comprobando",
        UpdateWords::ActionInstalling => "Instalando",
        UpdateWords::NotUpdating => "Esta versión no se actualiza sola.",
        UpdateWords::ActionDownloading => "Descargando {{percent}} %",
    }
}
