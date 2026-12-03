//! The remote pages' words in Spanish.

use super::PhoneRemoteWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys say the same word in this language"
)]
#[must_use]
pub(super) const fn text(key: PhoneRemoteWords) -> &'static str {
    match key {
        PhoneRemoteWords::Title => "Control remoto",
        PhoneRemoteWords::PairTitle => "Vincular un escritorio",
        PhoneRemoteWords::PairLead => {
            "En el escritorio, abre Control remoto y elige Vincular un teléfono. Escanea el código que muestra o pégalo aquí."
        },
        PhoneRemoteWords::Scan => "Escanear el código",
        PhoneRemoteWords::CodeLabel => "Código de vinculación",
        PhoneRemoteWords::CodePlaceholder => "Pega el código del escritorio",
        PhoneRemoteWords::ReadCode => "Usar este código",
        PhoneRemoteWords::Reading => "Leyendo el código",
        PhoneRemoteWords::ConfirmTitle => "¿Es este tu escritorio?",
        PhoneRemoteWords::ConfirmLead => {
            "Comprueba que el escritorio muestra la misma clave antes de vincular. El código sirve una vez y deja de funcionar a las {{time}}."
        },
        PhoneRemoteWords::Instance => "Instancia: {{instance}}",
        PhoneRemoteWords::Fingerprint => "Clave del escritorio: {{fingerprint}}",
        PhoneRemoteWords::NameLabel => "Nombre de este teléfono",
        PhoneRemoteWords::NamePlaceholder => "Mi teléfono",
        PhoneRemoteWords::Pair => "Vincular",
        PhoneRemoteWords::Cancel => "Cancelar",
        PhoneRemoteWords::Pairing => "Vinculando",
        PhoneRemoteWords::FailedTitle => "No se pudo vincular",
        PhoneRemoteWords::Expired => "Este código ha caducado. Crea uno nuevo en el escritorio.",
        PhoneRemoteWords::AlreadyUsed => "Este código ya se usó. Crea uno nuevo en el escritorio.",
        PhoneRemoteWords::WrongInstance => {
            "Este código es de {{found}}, pero este teléfono tiene la sesión iniciada en {{expected}}."
        },
        PhoneRemoteWords::RelayUnreachable => {
            "No se puede contactar con el relé de la instancia. Comprueba la conexión e inténtalo de nuevo."
        },
        PhoneRemoteWords::Unreadable => "Esto no es un código de vinculación.",
        PhoneRemoteWords::CameraDenied => {
            "La cámara no está permitida. Escribe el código o permite la cámara en los ajustes del teléfono."
        },
        PhoneRemoteWords::TryAgain => "Reintentar",
        PhoneRemoteWords::Desktops => "Escritorios vinculados",
        PhoneRemoteWords::NoDesktops => "Aún no hay ningún escritorio vinculado a este teléfono.",
        PhoneRemoteWords::Online => "Conectado",
        PhoneRemoteWords::NotOnline => "No conectado",
        PhoneRemoteWords::LastSeen => "Visto por última vez {{time}}",
        PhoneRemoteWords::Rename => "Cambiar nombre",
        PhoneRemoteWords::RenameLabel => "Nombre del escritorio",
        PhoneRemoteWords::Save => "Guardar",
        PhoneRemoteWords::Unpair => "Desvincular",
        PhoneRemoteWords::UnpairTitle => "¿Desvincular {{name}}?",
        PhoneRemoteWords::UnpairLead => {
            "El escritorio se desconecta al momento y este teléfono tendrá que vincularse de nuevo para acceder a él."
        },
        PhoneRemoteWords::Keep => "Mantener",
        PhoneRemoteWords::Loading => "Cargando",
        PhoneRemoteWords::Offline => "Este teléfono no tiene conexión.",
        PhoneRemoteWords::Refused => "La instancia rechazó el control remoto.",
        PhoneRemoteWords::LoadFailed => "No se pudo cargar: {{why}}",
        PhoneRemoteWords::Retry => "Reintentar",
        PhoneRemoteWords::Back => "Atrás",
        PhoneRemoteWords::Sessions => "Sesiones",
        PhoneRemoteWords::NoSessions => "Aún no hay sesiones en este escritorio.",
        PhoneRemoteWords::Connecting => "Conectando con {{name}}",
        PhoneRemoteWords::Reconnecting => "Reconectando con {{name}}, intento {{attempt}}",
        PhoneRemoteWords::LinkOffline => {
            "{{name}} no está conectado. Lo que ves puede estar desactualizado."
        },
        PhoneRemoteWords::Gone => {
            "{{name}} se ha ido. Puede estar en reposo o haber desactivado el control remoto."
        },
        PhoneRemoteWords::Working => "Trabajando",
        PhoneRemoteWords::NeedsYou => "Te necesita",
        PhoneRemoteWords::Done => "Hecho",
        PhoneRemoteWords::Error => "Error",
        PhoneRemoteWords::Background => "{{count}} en segundo plano",
        PhoneRemoteWords::Updated => "{{project}}, {{time}}",
        PhoneRemoteWords::You => "Tú: {{text}}",
        PhoneRemoteWords::Thinking => "Pensando",
        PhoneRemoteWords::Thought => "Pensó durante {{seconds}} s",
        PhoneRemoteWords::ThoughtPlain => "Pensamiento",
        PhoneRemoteWords::Tools => "{{count}} llamadas a herramientas",
        PhoneRemoteWords::ToolsRunning => "{{count}} llamadas a herramientas, {{running}} en curso",
        PhoneRemoteWords::ToolsFailed => "{{count}} llamadas a herramientas, {{failed}} fallidas",
        PhoneRemoteWords::ToolLine => "{{name}}: {{label}}, {{status}}",
        PhoneRemoteWords::ToolRunning => "en curso",
        PhoneRemoteWords::ToolDone => "hecho",
        PhoneRemoteWords::ToolError => "fallido",
        PhoneRemoteWords::Question => "El agente pregunta",
        PhoneRemoteWords::ReplyLabel => "Tu respuesta",
        PhoneRemoteWords::ReplyPlaceholder => "Escribe una respuesta",
        PhoneRemoteWords::Answer => "Responder",
        PhoneRemoteWords::Dismiss => "Descartar",
        PhoneRemoteWords::Answered => "Respondida",
        PhoneRemoteWords::Permission => "Se necesita permiso: {{action}}",
        PhoneRemoteWords::Approve => "Aprobar",
        PhoneRemoteWords::Deny => "Denegar",
        PhoneRemoteWords::Interrupted => "Detenido",
        PhoneRemoteWords::TurnFailed => "Este turno falló",
        PhoneRemoteWords::Composer => "Mensaje al escritorio",
        PhoneRemoteWords::ComposerPlaceholder => "Pregunta al agente del escritorio",
        PhoneRemoteWords::Stop => "Detener",
        PhoneRemoteWords::Opening => "Abriendo la sesión",
        PhoneRemoteWords::Empty => "Aún no hay nada en esta sesión.",
        PhoneRemoteWords::RenameUnoffered => {
            "El escritorio conserva el nombre que eligió. Aún no se puede cambiar desde el teléfono."
        },
        PhoneRemoteWords::Revoked => {
            "{{name}} desvinculó este teléfono. Vuelve a vincularlo con un código nuevo."
        },
        PhoneRemoteWords::KeyChanged => {
            "{{name}} respondió con otra clave. Vuelve a vincularlo con un código nuevo para confiar en ella."
        },
        PhoneRemoteWords::NotPaired => {
            "No hay ningún escritorio vinculado, así que el teléfono no pudo enviarlo."
        },
        PhoneRemoteWords::DesktopRefused => {
            "El escritorio lo rechazó. Puede que la sesión haya avanzado."
        },
        PhoneRemoteWords::LinkFailed => {
            "El enlace con el escritorio falló antes de que respondiera."
        },
        PhoneRemoteWords::PairAgain => "Volver a vincular",
        PhoneRemoteWords::Unknown => "Algo que el teléfono no puede mostrar: {{label}}",
    }
}
