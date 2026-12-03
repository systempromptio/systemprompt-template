//! The update views' words in Spanish.

use super::UpdateFlowWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: UpdateFlowWords) -> &'static str {
    match key {
        UpdateFlowWords::PillNew => "Nueva versión {{version}}",
        UpdateFlowWords::PillDownloading => "Descargando {{version}}: {{percent}} %",
        UpdateFlowWords::PillDownloadingSoon => "Descargando {{version}}",
        UpdateFlowWords::PillReady => "Instalar y reiniciar",
        UpdateFlowWords::PillRequired => "Reinicio para actualizar en {{time}}",
        UpdateFlowWords::PillFailed => "La actualización falló: reintentar",
        UpdateFlowWords::PillInstalling => "Instalando…",
        UpdateFlowWords::FlowTitle => "La versión {{version}} está lista",
        UpdateFlowWords::FlowRequiredTitle => "La versión {{version}} es obligatoria",
        UpdateFlowWords::FlowFrom => "Tienes la versión {{current}}.",
        UpdateFlowWords::WhatsNew => "Novedades",
        UpdateFlowWords::NotesLoading => "Cargando las novedades",
        UpdateFlowWords::NotesEmpty => "Esta versión no enumera cambios.",
        UpdateFlowWords::NotesOffline => {
            "Estás sin conexión: las novedades aparecen cuando vuelvas a conectarte."
        },
        UpdateFlowWords::NotesRefused => "Tu organización no muestra aquí las notas de la versión.",
        UpdateFlowWords::NotesFailed => "Las novedades no se cargaron: {{reason}}",
        UpdateFlowWords::Downloading => "Descargando: {{percent}} %",
        UpdateFlowWords::DownloadingSoon => "Descargando",
        UpdateFlowWords::Installing => {
            "Instalando la actualización. La aplicación se reinicia sola."
        },
        UpdateFlowWords::Countdown => {
            "Esta versión es obligatoria: la aplicación se reinicia para instalarla en {{time}}. Guarda tu trabajo."
        },
        UpdateFlowWords::Failed => "La actualización no se instaló: {{reason}}",
        UpdateFlowWords::WillTonight => {
            "La actualización se instala esta noche, mientras no estás."
        },
        UpdateFlowWords::WillOnQuit => "La actualización se instala la próxima vez que salgas.",
        UpdateFlowWords::Later => "Más tarde",
        UpdateFlowWords::Tonight => "Esta noche",
        UpdateFlowWords::OnQuit => "Al salir",
        UpdateFlowWords::RestartNow => "Reiniciar ahora",
        UpdateFlowWords::Retry => "Reintentar",
        UpdateFlowWords::Close => "Cerrar",
        UpdateFlowWords::KeepRunning => "Seguir en marcha al cerrar",
        UpdateFlowWords::KeepRunningOn => {
            "Las tareas de este dispositivo siguen en marcha con la ventana cerrada."
        },
        UpdateFlowWords::KeepRunningOff => {
            "Las tareas de este dispositivo solo se ejecutan con la aplicación abierta."
        },
        UpdateFlowWords::CloseTitle => "{{app}} sigue en marcha",
        UpdateFlowWords::CloseText => {
            "Cerrar la ventana deja {{app}} en marcha, así que las tareas de este dispositivo continúan. La sincronización, Drive y el control remoto se detienen al salir. Cámbialo en Ajustes, Actualizaciones."
        },
        UpdateFlowWords::CloseKeep => "Seguir en marcha",
        UpdateFlowWords::CloseQuit => "Salir",
        UpdateFlowWords::AboutVersion => "Versión",
        UpdateFlowWords::AboutChannel => "Canal",
        UpdateFlowWords::AboutCohort => "Grupo de despliegue",
        UpdateFlowWords::AboutFacts => "Acerca de esta versión",
        UpdateFlowWords::AboutCheck => "Buscar actualizaciones",
        UpdateFlowWords::AboutChecking => "Comprobando…",
        UpdateFlowWords::AboutInstall => "Reiniciar para actualizar",
        UpdateFlowWords::AboutDownload => "Descargar la actualización",
        UpdateFlowWords::AboutCurrent => "{{app}} está actualizado.",
        UpdateFlowWords::AboutFailed => {
            "{{app}} no pudo buscar actualizaciones. Inténtalo de nuevo en un momento."
        },
        UpdateFlowWords::AboutDownloadingVersion => "Descargando la versión {{version}}…",
        UpdateFlowWords::AboutAvailable => "La versión {{version}} está disponible.",
        UpdateFlowWords::AboutSupport => "Soporte",
        UpdateFlowWords::CmdOpen => "Mostrar la actualización",
        UpdateFlowWords::CmdLater => "Instalar la actualización más tarde",
        UpdateFlowWords::CmdTonight => "Instalar la actualización esta noche",
        UpdateFlowWords::CmdOnQuit => "Instalar la actualización al salir",
        UpdateFlowWords::CmdRestart => "Reiniciar para instalar la actualización",
        UpdateFlowWords::CmdRetry => "Reintentar la actualización",
        UpdateFlowWords::CmdDownload => "Descargar la actualización desde su página",
        UpdateFlowWords::CmdToggleKeep => "Seguir en marcha al cerrar, sí o no",
        UpdateFlowWords::CmdKeep => "Seguir en marcha con la ventana cerrada",
        UpdateFlowWords::CmdQuit => "Salir al cerrar la ventana",
        UpdateFlowWords::CmdSupport => "Abrir el soporte",
    }
}
