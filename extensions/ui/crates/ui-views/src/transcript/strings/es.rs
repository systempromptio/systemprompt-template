//! The transcript's words in Spanish.

use super::TranscriptWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: TranscriptWords) -> &'static str {
    match key {
        TranscriptWords::Transcript => "Conversación",
        TranscriptWords::Loading => "Cargando la conversación",
        TranscriptWords::You => "Tú",
        TranscriptWords::Assistant => "Asistente",
        TranscriptWords::Copy => "Copiar",
        TranscriptWords::Copied => "Copiado",
        TranscriptWords::RevertToHere => "Volver hasta aquí",
        TranscriptWords::ShowMore => "Mostrar más",
        TranscriptWords::ShowLess => "Mostrar menos",
        TranscriptWords::MessageActions => "Acciones del mensaje",
        TranscriptWords::Reasoning => "Razonamiento",
        TranscriptWords::ReasoningLive => "Razonando ahora",
        TranscriptWords::ReasoningFor => "Razonando ahora · {{seconds}} s",
        TranscriptWords::Working => "Trabajando",
        TranscriptWords::ShowDetails => "Mostrar detalles: {{what}}",
        TranscriptWords::HideDetails => "Ocultar detalles: {{what}}",
        TranscriptWords::Input => "Entrada",
        TranscriptWords::Output => "Salida",
        TranscriptWords::Changes => "Cambios",
        TranscriptWords::NewBelow => "Mensajes nuevos abajo",
        TranscriptWords::NewBelowMany => "{{count}} mensajes nuevos abajo",
        TranscriptWords::JumpToEnd | TranscriptWords::PaletteJump => "Ir al último mensaje",
        TranscriptWords::LoadEarlier => "Cargar mensajes anteriores ({{count}} más)",
        TranscriptWords::Retry => "Reintentar",
        TranscriptWords::RetryLoad => "Volver a intentarlo",
        TranscriptWords::Approval => "Solicitud de aprobación",
        TranscriptWords::AskedBy => "de {{agent}}",
        TranscriptWords::Compacted => "Los turnos anteriores se resumieron para ahorrar espacio",
        TranscriptWords::Unavailable => "Conversación no disponible",
        TranscriptWords::OfflineTitle => "Sin conexión",
        TranscriptWords::Offline => "Los mensajes nuevos llegarán cuando vuelva la conexión.",
        TranscriptWords::FactRule => "Retenida por",
        TranscriptWords::FactGrant => "Aprobar permite",
        TranscriptWords::GrantOnce => "Esta llamada, una vez",
        TranscriptWords::FactLapses => "Caduca",
        TranscriptWords::LapsesNow => "Ahora",
        TranscriptWords::LapsesMinutes => "En {{minutes}} min",
        TranscriptWords::LapsesHours => "En {{hours}} h {{minutes}} min",
        TranscriptWords::TimedOut => {
            "Caducó antes de que nadie respondiera; la llamada no se ejecutó"
        },
        TranscriptWords::WaitingDecision => "Esperando tu decisión",
        TranscriptWords::GoToRequest => "Ir a la solicitud en el lugar del editor",
        TranscriptWords::NotFound => "La instancia ya no tiene esta solicitud",
        TranscriptWords::RuleHeld => "Regla: {{rule}}",
        TranscriptWords::Running => "En ejecución",
        TranscriptWords::Waiting => "En espera",
        TranscriptWords::Done => "Hecho",
        TranscriptWords::FailedTool => "La herramienta falló",
        TranscriptWords::RuleTitle => "Bloqueado por una regla",
        TranscriptWords::DeniedByYou => "Lo denegaste",
        TranscriptWords::Stopped => "Detenido",
        TranscriptWords::NextRule => {
            "Cambia la regla en Ajustes, Permisos, o prueba de otra forma."
        },
        TranscriptWords::NextRejected => "Di qué hacer en su lugar en tu próximo mensaje.",
        TranscriptWords::NextTool => "El asistente lo ve y puede volver a intentarlo.",
        TranscriptWords::NextLoad => "Comprueba la conexión y vuelve a intentarlo.",
        TranscriptWords::NextApproval => "Apruébala o deniégala de nuevo.",
        TranscriptWords::NextStream => {
            "Lo recibido se conserva. Vuelve a intentarlo para seguirlo."
        },
        TranscriptWords::NextRefused => "Pide acceso a un administrador o abre otra conversación.",
        TranscriptWords::Paused => {
            "En pausa mientras la app está en segundo plano. Se pondrá al día cuando vuelvas."
        },
        TranscriptWords::RefusedOpen => "La instancia se negó a abrir esta conversación",
        TranscriptWords::Reconnecting => "Conexión perdida. Reconectando",
        TranscriptWords::ReconnectingAttempt => {
            "Conexión perdida. Reconectando, intento {{attempt}}"
        },
        TranscriptWords::SentAt => "Enviado {{ago}}, {{at}}",
        TranscriptWords::AtUtc => "{{date}}, {{time}} UTC",
        TranscriptWords::ApprovedOnce => "Aprobado una vez",
        TranscriptWords::ApprovedSession => "Aprobado para esta sesión",
        TranscriptWords::AlwaysAllowed => "Permitido siempre",
        TranscriptWords::Denied => "Denegado",
        TranscriptWords::DeniedBecause => "Denegado: {{reason}}",
        TranscriptWords::DecidedByYou => "{{decision}} por ti",
        TranscriptWords::DecidedElsewhere => "{{decision}} en otro dispositivo",
        TranscriptWords::DecidedByOther => "{{decision}} por {{who}} en otro dispositivo",
        TranscriptWords::Today => "Hoy",
        TranscriptWords::Yesterday => "Ayer",
        TranscriptWords::DaysAgo => "Hace {{count}} días",
        TranscriptWords::LastWeek => "La semana pasada",
        TranscriptWords::WeeksAgo => "Hace {{count}} semanas",
        TranscriptWords::JustNow => "ahora mismo",
        TranscriptWords::MinAgo => "hace {{count}} min",
        TranscriptWords::HoursAgo => "hace {{count}} h",
        TranscriptWords::DaysShort => "hace {{count}} d",
        TranscriptWords::ExitCode => "Salida {{code}}",
        TranscriptWords::WillRead => "El asistente leerá este archivo.",
        TranscriptWords::WillReadMany => "El asistente leerá estos archivos.",
        TranscriptWords::WillChange => "El asistente modificará este archivo.",
        TranscriptWords::WillChangeMany => "El asistente modificará estos archivos.",
        TranscriptWords::WillRun => "El asistente ejecutará este comando.",
        TranscriptWords::WillFetch => "El asistente obtendrá esta dirección.",
        TranscriptWords::WillOutside => {
            "El asistente trabajará fuera del proyecto, en esta carpeta."
        },
        TranscriptWords::WillUse => {
            "El asistente usará {{permission}} sobre lo que se muestra abajo."
        },
        TranscriptWords::TokenOne => "{{count}} token",
        TranscriptWords::TokenOther => "{{count}} tokens",
        TranscriptWords::UsageFirst => "primer token en {{time}}",
        TranscriptWords::UsageIn => "{{count}} de entrada",
        TranscriptWords::UsageInCached => "{{count}} de entrada ({{cached}} en caché)",
        TranscriptWords::UsageOut => "{{count}} de salida",
        TranscriptWords::PaletteFocusHeld => "Ir a la solicitud en espera",
        TranscriptWords::PaletteEarlier => "Cargar mensajes anteriores",
        TranscriptWords::PaletteReload => "Recargar la conversación",
        TranscriptWords::PaletteCopy => "Copiar el mensaje seleccionado",
        TranscriptWords::PaletteRevert => "Volver al mensaje seleccionado",
        TranscriptWords::PaletteOpenReference => "Abrir la conversación mencionada",
    }
}
