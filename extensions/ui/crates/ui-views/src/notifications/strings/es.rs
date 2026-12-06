//! The inbox's words in Spanish.

use super::NoticeWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: NoticeWords) -> &'static str {
    match key {
        NoticeWords::Inbox => "Bandeja de entrada",
        NoticeWords::Summary => "Lo que pasó mientras no estabas, lo más reciente primero.",
        NoticeWords::List => "Notificaciones",
        NoticeWords::MarkAll => "Marcar todo como leído",
        NoticeWords::More => "Mostrar anteriores",
        NoticeWords::Empty => "No hay nada nuevo.",
        NoticeWords::Unavailable => "Bandeja de entrada no disponible",
        NoticeWords::Retry => "Reintentar",
        NoticeWords::Toasts => "Notificaciones mientras trabajas",
        NoticeWords::Open => "Abrir",
        NoticeWords::UnreadRow => "Sin leer: {{title}}",
        NoticeWords::AllRead => "Todo leído",
        NoticeWords::UnreadOne | NoticeWords::UnreadOther => "{{count}} sin leer",
        NoticeWords::UnreadCappedOne | NoticeWords::UnreadCappedOther => "{{count}}+ sin leer",
        NoticeWords::Today => "Hoy",
        NoticeWords::Yesterday => "Ayer",
        NoticeWords::PreviousWeek => "Últimos 7 días",
        NoticeWords::PreviousMonth => "Últimos 30 días",
        NoticeWords::Older => "Anteriores",
        NoticeWords::Marking => "Guardando",
        NoticeWords::MarkRefused => "No guardado",
        NoticeWords::ActionFailed => "Ese cambio no se guardó. {{cause}}",
        NoticeWords::PushAsk => {
            "Permite las notificaciones para enterarte de aprobaciones y ejecuciones terminadas."
        },
        NoticeWords::PushAllow => "Permitir",
        NoticeWords::PushDenied => "Las notificaciones están desactivadas para esta aplicación.",
        NoticeWords::PushSettings => "Abrir ajustes",
        NoticeWords::PushUnavailable => "Esta versión no puede recibir notificaciones.",
        NoticeWords::PushReady => "Este teléfono no está registrado para recibir notificaciones.",
        NoticeWords::PushRegister => "Registrar",
        NoticeWords::PushRegistering => "Registrando este teléfono para las notificaciones",
        NoticeWords::PushRevoke => "Detener",
        NoticeWords::PushRevoked => "Las notificaciones están detenidas en este teléfono.",
        NoticeWords::PushFailed => {
            "No se pudo registrar este teléfono para las notificaciones. {{cause}}"
        },
        NoticeWords::PushRefused => "Se rechazó el token de notificaciones de este teléfono.",
        NoticeWords::PushRegistered => {
            "Registrado para notificaciones mediante {{provider}} {{when}}."
        },
        NoticeWords::Opening => "Abriendo la notificación",
        NoticeWords::OpenUnknown => "Esta notificación ya no está en la instancia.",
        NoticeWords::OpenFailed => "No se pudo abrir la notificación.",
        NoticeWords::OpenUnavailable => {
            "Esta notificación lleva a {{destination}}, que este dispositivo no ofrece."
        },
        NoticeWords::BackToInbox => "Volver a la bandeja de entrada",
        NoticeWords::NotStated => "La instancia aún no ha indicado si ofrece esto aquí.",
        NoticeWords::Closed => "{{destination}} no disponible",
        NoticeWords::CmdOpen => "Abrir la notificación seleccionada",
        NoticeWords::CmdRead => "Marcar como leída la notificación seleccionada",
        NoticeWords::CmdAll => "Marcar todas las notificaciones como leídas",
        NoticeWords::CmdRefresh => "Actualizar la bandeja de entrada",
        NoticeWords::CmdMore => "Mostrar notificaciones anteriores",
        NoticeWords::CmdAsk => "Solicitar acceso a la bandeja de entrada",
        NoticeWords::CmdAllowPush => "Permitir notificaciones en este dispositivo",
        NoticeWords::CmdOsPush => "Abrir los ajustes de notificaciones del sistema",
        NoticeWords::CmdRegisterPush => "Activar las notificaciones push",
        NoticeWords::CmdRevokePush => "Desactivar las notificaciones push",
        NoticeWords::CmdRetryMark => "Volver a marcar la notificación como leída",
        NoticeWords::CmdRetryOpening => "Volver a abrir la notificación",
        NoticeWords::CmdOpenReference => "Abrir la conversación mencionada",
        NoticeWords::PushAskTitle => "Recibe avisos en este teléfono",
        NoticeWords::PushDeniedTitle => "Las notificaciones están desactivadas",
        NoticeWords::PushFailedTitle => "No se pudieron activar las notificaciones",
        NoticeWords::EmptyTitle => "Estás al día.",
        NoticeWords::EmptyNext => {
            "Aquí aparecen las menciones, los resultados y las solicitudes para ti."
        },
        NoticeWords::Loading => "Cargando notificaciones",
        NoticeWords::StaleSince => "Mostrado desde {{when}}. {{cause}}",
        NoticeWords::Refresh => "Actualizar",
        NoticeWords::NotHere => "No disponible aquí",
        NoticeWords::UnreadMark => "Sin leer",
        NoticeWords::RowSaid => "{{title}}, {{body}}, {{when}}",
        NoticeWords::Detail => "Notificación",
        NoticeWords::Received => "{{day}}, {{when}}",
        NoticeWords::FilterLabel => "Mostrar",
        NoticeWords::FilterAll => "Todas",
        NoticeWords::FilterUnread => "Sin leer",
        NoticeWords::Sources => "Orígenes",
        NoticeWords::SourceDrive => "Drive",
        NoticeWords::SourceMessages => "Mensajes",
        NoticeWords::SourceScheduled => "Programadas",
        NoticeWords::SourceCrm => "CRM",
        NoticeWords::SourceBrain => "Brain",
        NoticeWords::SourceSystem => "Sistema",
        NoticeWords::GroupShared => "{{actor}} compartió {{count}} archivos",
        NoticeWords::GroupMentioned => "{{actor}} te mencionó {{count}} veces",
        NoticeWords::GroupPublished => "{{actor}} publicó {{count}} novedades",
        NoticeWords::GroupIssueReported => "{{actor}} informó de {{count}} incidencias",
        NoticeWords::GroupIssueChanged => "{{actor}} actualizó {{count}} incidencias",
        NoticeWords::GroupOther => "{{count}} notificaciones de {{actor}}",
        NoticeWords::GroupUnread => "{{count}} sin leer",
        NoticeWords::MarkGroup => "Marcar como leídas",
        NoticeWords::Expand => "Ver elementos",
        NoticeWords::Collapse => "Ocultar elementos",
        NoticeWords::HideRead => "Ocultar leídas",
        NoticeWords::Counts => "{{unread}} sin leer · {{total}} en total",
        NoticeWords::NoMatchTitle => "Nada coincide con este filtro.",
        NoticeWords::NoMatchNext => "Elige Todas u otro origen para ver más.",
        NoticeWords::AllHiddenTitle => "Todo está leído.",
        NoticeWords::AllHiddenNext => {
            "Las notificaciones leídas están ocultas. Desactiva Ocultar leídas para verlas."
        },
        NoticeWords::ByAgent => "{{actor}} (agente)",
        NoticeWords::SummaryMany => "{{count}} notificaciones nuevas",
    }
}
