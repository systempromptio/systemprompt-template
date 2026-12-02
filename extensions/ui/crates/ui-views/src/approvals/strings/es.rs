//! The approvals page's words in Spanish.

use super::ApprovalWords;

#[must_use]
pub(super) const fn text(key: ApprovalWords) -> &'static str {
    match key {
        ApprovalWords::Approvals => "Aprobaciones",
        ApprovalWords::List => "Solicitudes de aprobación y decisiones recientes",
        ApprovalWords::Waiting => "Pendientes de ti",
        ApprovalWords::Recent => "Decisiones recientes",
        ApprovalWords::Empty => "No hay nada pendiente ni se ha decidido nada recientemente.",
        ApprovalWords::Unavailable => "Aprobaciones no disponibles",
        ApprovalWords::Retry => "Reintentar",
        ApprovalWords::LapsesNow => "Caduca ahora",
        ApprovalWords::LapsesMinutes => "Caduca en {{count}} min",
        ApprovalWords::LapsesHours => "Caduca en {{hours}} h {{minutes}} min",
        ApprovalWords::Allowed => "Aprobado una vez",
        ApprovalWords::AllowedForSession => "Aprobado para la sesión",
        ApprovalWords::AllowedAlways => "Permitido siempre",
        ApprovalWords::Denied => "Denegado",
        ApprovalWords::ByYou => "{{decision}} por ti",
        ApprovalWords::Elsewhere => "{{decision}} en otro dispositivo",
        ApprovalWords::TimedOut => "Caducado",
        ApprovalWords::WaitingLabel => "{{tool}}, solicitado por {{agent}}",
        ApprovalWords::CmdOpen => "Abrir esta solicitud",
        ApprovalWords::CmdReload => "Recargar las aprobaciones",
    }
}
