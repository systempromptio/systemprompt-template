//! The window's own words in Spanish.

use super::HostWords;

#[must_use]
pub(super) const fn text(key: HostWords) -> &'static str {
    match key {
        HostWords::Palette => "Paleta de comandos",
        HostWords::GroupGeneral => "General",
        HostWords::GroupSettings => "Ajustes",
        HostWords::GroupView => "Vista",
        HostWords::ChooseModel => "Elegir modelo",
        HostWords::SettingsSection => "Ajustes: {{section}}",
        HostWords::LightScheme => "Usar el esquema claro",
        HostWords::DarkScheme => "Usar el esquema oscuro",
        HostWords::SignOut => "Cerrar sesión",
        HostWords::PaneBack => "Panel de trabajo: Atrás",
        HostWords::PaneForward => "Panel de trabajo: Adelante",
        HostWords::PaneClose => "Panel de trabajo: Cerrar",
        HostWords::Open => "Abrir",
        HostWords::SendFailed => "Un mensaje no se envió",
        HostWords::CompactFailed => "La sesión no se compactó",
        HostWords::DeleteFailed => "La sesión no se eliminó",
        HostWords::RevertFailed => "La sesión no se revirtió",
        HostWords::RestoreFailed => "La sesión no se restauró",
        HostWords::RenameFailed => "La sesión no se renombró",
        HostWords::SignOutFailed => "El cierre de sesión no terminó",
        HostWords::PrefsNotSaved => "Los ajustes de la ventana no se guardaron",
        HostWords::FormFailed => "El formulario no se envió",
        HostWords::LogsNotShown => "La carpeta de registros no se abrió",
        HostWords::DriveConflict => "Un archivo del Drive cambió en dos sitios",
        HostWords::ConflictWords => {
            "{{path}} cambió aquí y en la instancia. La otra copia se guarda como {{sibling}}."
        },
        HostWords::Restart => "Reiniciar",
        HostWords::Download => "Descargar",
        HostWords::TryAgain => "Reintentar",
        HostWords::UpToDate => "Tienes la última versión",
        HostWords::UpdateCheckFailed => "La comprobación de actualizaciones no terminó",
        HostWords::UpdateDownloadFailed => "La actualización no se descargó",
        HostWords::UpdateInstallFailed => "La actualización no se instaló",
        HostWords::VersionCurrent => "La versión {{version}} de esta aplicación es la actual.",
        HostWords::VersionReady => "La versión {{version}} está lista",
        HostWords::VersionAvailable => "La versión {{version}} está disponible",
        HostWords::UpdatedTo => "Actualizado a {{version}}",
        HostWords::TrayShow => "Mostrar {{app}}",
        HostWords::TrayNewSession => "Nueva sesión",
        HostWords::TrayQuit => "Salir de {{app}}",
        HostWords::TrayRunningOne => "{{count}} sesión en curso",
        HostWords::TrayRunningOther => "{{count}} sesiones en curso",
        HostWords::TrayAwaiting => "esperando tu aprobación",
        HostWords::TrayUnreadOne => "{{count}} notificación sin leer",
        HostWords::TrayUnreadOther => "{{count}} notificaciones sin leer",
        HostWords::ChooseFolder => "Elegir carpeta",
        HostWords::TrayTooltip => "{{app}}: {{status}}",
        HostWords::FailureCause => "{{app}} no pudo iniciarse: {{cause}}.",
        HostWords::FailureArguments => "no se entendieron los argumentos de inicio ({{detail}})",
        HostWords::FailureData => "no se pudieron abrir sus datos ({{detail}})",
        HostWords::FailureDriver => "no se pudo iniciar el controlador de pruebas ({{detail}})",
        HostWords::FailureWindow => "no se pudo abrir la ventana ({{detail}})",
        HostWords::FailureLogAt => "El registro está en {{folder}}.",
        HostWords::FailureNoLog => {
            "No se pudo escribir ningún archivo de registro; la causa anterior es todo lo que hay."
        },
        HostWords::FailureOpenLog => "Abrir carpeta de registros",
        HostWords::FailureQuit => "Salir",
    }
}
