//! The Brain's words in Spanish.

use super::BrainWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: BrainWords) -> &'static str {
    match key {
        BrainWords::Brain => "Brain",
        BrainWords::Facts => "Hechos",
        BrainWords::Loading => "Cargando el Brain",
        BrainWords::Search => "Buscar hechos",
        BrainWords::SearchHint => "Buscar",
        BrainWords::Filters => "Filtros",
        BrainWords::LoadMore => "Cargar más hechos",
        BrainWords::MoreToLoad => "Quedan más hechos por cargar",
        BrainWords::FactDescription => "{{status}}, {{meta}}",
        BrainWords::PinnedDescription => "Fijado, {{status}}, {{meta}}",
        BrainWords::Retry => "Reintentar",
        BrainWords::NextLoad => "Comprueba la conexión y vuelve a intentarlo.",
        BrainWords::Empty => {
            "Todavía no hay hechos; aquí llegan las propuestas de memoria aceptadas."
        },
        BrainWords::NoMatches => "Ningún hecho coincide.",
        BrainWords::Unavailable => "Brain no disponible",
        BrainWords::OfflineTitle => "Sin conexión",
        BrainWords::Offline => "Los hechos aparecen cuando vuelva la conexión",
        BrainWords::Saved => "Se muestran los hechos tal como se guardaron {{when}}",
        BrainWords::DeniedTitle => "Brain bloqueado por una política",
        BrainWords::Denied => "Tu cuenta no puede leer el Brain en esta instancia",
        BrainWords::NextDenied => "Pide acceso a un administrador.",
        BrainWords::AskAccess => "Pedir acceso",
        BrainWords::InvalidSearch => "Esa búsqueda no es un filtro que el Brain acepte: {{cause}}",
        BrainWords::WithheldTitle => "Brain no disponible aquí",
        BrainWords::Withheld => "Esta instancia no admite el Brain para esta aplicación.",
        BrainWords::NextWithheld => {
            "Pide a un administrador que admita la extensión Brain para esta aplicación en la instancia."
        },
        BrainWords::DetachedTitle => "Ninguna instancia conectada",
        BrainWords::Detached => {
            "El Brain aparece cuando esta aplicación se conecta a una instancia."
        },
        BrainWords::NextDetached => "Inicia sesión en una instancia en Ajustes, Cuenta.",
        BrainWords::DisabledTitle => "Brain desactivado",
        BrainWords::Disabled => {
            "Esta instancia indica que su Brain está desactivado, así que no hay hechos ni propuestas que mostrar."
        },
        BrainWords::NextDisabled => {
            "Pide a un administrador que ponga brain.enabled a true en el perfil de la instancia y la reinicie."
        },
        BrainWords::Fact => "Hecho",
        BrainWords::FactLoading => "Cargando el hecho",
        BrainWords::CloseFact => "Cerrar el hecho",
        BrainWords::Source => "Origen",
        BrainWords::Recorded => "Registrado",
        BrainWords::Fields => "Campos",
        BrainWords::Timeline => "Historial",
        BrainWords::NoTimeline => "No hay revisiones registradas.",
        BrainWords::TimelineLabel => "{{change}}, {{by}}, {{when}}",
        BrainWords::Proposals => "Propuestas de memoria",
        BrainWords::Accept => "Aceptar",
        BrainWords::Reject => "Rechazar",
        BrainWords::Accepting => "Recordando",
        BrainWords::Rejecting => "Rechazando",
        BrainWords::Approved => "Propuesta aceptada; el Brain ya la recuerda.",
        BrainWords::Rejected => "Propuesta rechazada; no se ha recordado nada.",
        BrainWords::RefusedTitle => "Decisión rechazada",
        BrainWords::NextRefused => "La propuesta vuelve a la cola; decide de nuevo.",
        BrainWords::PendingOne => "{{count}} propuesta pendiente",
        BrainWords::PendingOther => "{{count}} propuestas pendientes",
        BrainWords::From => "Procedente de {{source}}, {{ago}}",
        BrainWords::FactMeta => "{{kind}}, {{source}}, {{when}}",
        BrainWords::Named => "{{what}}: {{name}}",
        BrainWords::FailNoInstance => "No hay ninguna instancia con el Brain conectada",
        BrainWords::FailUnconfirmed => "La instancia todavía no ha confirmado su Brain",
        BrainWords::FailDisabled => "El Brain está desactivado en esta instancia",
        BrainWords::FailNotFound => "Ese hecho o propuesta ya no es visible para ti",
        BrainWords::FailForbidden => "Tu cuenta no puede hacer eso en esta instancia",
        BrainWords::FailTombstoned => "Ese hecho se borró y no puede volver a registrarse",
        BrainWords::FailConflict => "Esa propuesta cambió mientras tanto",
        BrainWords::FailInvalid => "La instancia no aceptó esa solicitud",
        BrainWords::FailSignedOut => "Tu sesión ha caducado",
        BrainWords::FailRateLimited => "La instancia está ocupada",
        BrainWords::FailUnreachable => "No se pudo contactar con la instancia",
        BrainWords::FailUnexpected => {
            "La instancia respondió de una forma que esta aplicación no entiende"
        },
        BrainWords::NextSignedOut => "Vuelve a iniciar sesión y reinténtalo.",
        BrainWords::NextRefresh => "Actualiza la lista.",
        BrainWords::NextConflict => "Actualiza y vuelve a decidir.",
        BrainWords::NextTurnOn => "Pide a un administrador que lo active.",
        BrainWords::NextInvalid => "Prueba de otra forma o pregunta a un administrador.",
        BrainWords::NextMoment => "Vuelve a intentarlo en un momento.",
        BrainWords::Entered => "Introducido a mano",
        BrainWords::FromSession => "De una sesión",
        BrainWords::FromDocument => "De un documento",
        BrainWords::FromComment => "De un comentario",
        BrainWords::FromRun => "De una ejecución de agente",
        BrainWords::AcrossSessions => "Visto en varias sesiones",
        BrainWords::FromSystem => "De {{system}}",
        BrainWords::CmdToggleFilter => "Activar o desactivar este filtro",
        BrainWords::CmdClearFilters => "Borrar los filtros del Brain",
        BrainWords::CmdReload => "Recargar el Brain",
        BrainWords::CmdOpenInstance => "Abrir los ajustes de la instancia",
        BrainWords::CmdAsk => "Pedir acceso al Brain",
    }
}
