//! The governance views' words in Spanish.

use super::GovernanceWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: GovernanceWords) -> &'static str {
    match key {
        GovernanceWords::Line => "Gobernanza",
        GovernanceWords::Summary => {
            "Las reglas vigentes en esta sesión y cada decisión que tomaron."
        },
        GovernanceWords::Detail => "Gobernanza de esta sesión",
        GovernanceWords::Rules => "Reglas de esta sesión",
        GovernanceWords::Decisions => "Decisiones recientes",
        GovernanceWords::NoRules => {
            "No tienes reglas propias; se aplica la predeterminada de la instancia."
        },
        GovernanceWords::NoDecisions => "Aún no hay decisiones.",
        GovernanceWords::AskAccess => "Solicitar acceso",
        GovernanceWords::Loading => "Cargando",
        GovernanceWords::Retry => "Reintentar",
        GovernanceWords::Unavailable => "Gobernanza no disponible",
        GovernanceWords::NextLoad => "Comprueba la conexión y vuelve a intentarlo.",
        GovernanceWords::RefusedTitle => "Bloqueado por la política",
        GovernanceWords::NextAsk => {
            "Solicita acceso y un administrador verá la regla y su alcance."
        },
        GovernanceWords::Covering => "Abarca {{scope}}.",
        GovernanceWords::Instance => "Instancia",
        GovernanceWords::Stale => "Última actualización: {{when}}. {{cause}}",
        GovernanceWords::AgoNow => "ahora mismo",
        GovernanceWords::AgoMinutes => "hace {{count}} min",
        GovernanceWords::AgoHours => "hace {{count}} h",
        GovernanceWords::AgoYesterday => "ayer",
        GovernanceWords::AgoDays => "hace {{count}} días",
        GovernanceWords::FailUnreachable => "no se puede contactar con la instancia",
        GovernanceWords::FailRateLimited => "la instancia pidió reducir el ritmo",
        GovernanceWords::FailRefused => "la instancia rechazó el inicio de sesión",
        GovernanceWords::FailKeyChanged => "cambió la clave de firma de la instancia",
        GovernanceWords::FailBadSignature => "no se pudo verificar la firma de la política",
        GovernanceWords::FailStale => "la política es más antigua que la aplicada",
        GovernanceWords::FailInvalid => "no se pudo leer la política",
        GovernanceWords::FailInsecure => "la conexión no es segura",
        GovernanceWords::FailService => "la instancia tuvo un problema",
        GovernanceWords::FailHostWithheld => "la instancia no ofrece la aplicación de escritorio",
        GovernanceWords::FailNotEnabled => {
            "la aplicación de escritorio no está habilitada para esta cuenta"
        },
        GovernanceWords::SignedOut => "Sesión cerrada",
        GovernanceWords::Inactive => "Inactivo",
        GovernanceWords::NoSync => "Sincronización desactivada",
        GovernanceWords::Waiting => "Esperando para sincronizar",
        GovernanceWords::Syncing => "Sincronizando",
        GovernanceWords::Synced => "Sincronizado {{when}}",
        GovernanceWords::SyncFailed => "La sincronización falló {{when}}",
        GovernanceWords::SourceInstance => "Política de la instancia",
        GovernanceWords::SourceOrganisation => "Política de la organización",
        GovernanceWords::SourceUser => "Tu configuración",
        GovernanceWords::SourceProject => "Configuración del proyecto",
        GovernanceWords::SourceDefault => "Predeterminada",
        GovernanceWords::Allow => "Permitir",
        GovernanceWords::Ask => "Preguntar",
        GovernanceWords::Deny => "Denegar",
        GovernanceWords::ScopeBare => "llamadas a {{permission}}",
        GovernanceWords::ScopeEvery => "cada llamada a {{permission}}",
        GovernanceWords::ScopeMatching => "llamadas a {{permission}} que coinciden con {{pattern}}",
        GovernanceWords::RuleLabel => "{{action}}: {{scope}}, según {{source}}",
        GovernanceWords::Allowed => "Permitido",
        GovernanceWords::Asked => "Consultado",
        GovernanceWords::Denied => "Denegado",
        GovernanceWords::PhraseInstance => "la política de la instancia",
        GovernanceWords::PhraseOrganisation => "la política de la organización",
        GovernanceWords::PhraseUser => "tu configuración",
        GovernanceWords::PhraseProject => "la configuración del proyecto",
        GovernanceWords::PhraseDefault => "la política predeterminada",
        GovernanceWords::Denial => "Una regla de {{source}} bloquea {{scope}}.",
        GovernanceWords::LastAllowed => "permitido",
        GovernanceWords::LastAsked => "con consulta previa",
        GovernanceWords::LastDenied => "denegado",
        GovernanceWords::LastDecision => "{{tool}} {{verb}}, {{when}}",
        GovernanceWords::FixSyncNow => "Sincronizar ahora",
        GovernanceWords::FixSignIn => "Volver a iniciar sesión",
        GovernanceWords::FixReviewKey => "Revisar la clave",
        GovernanceWords::FixAskAdministrator => "Consultar a un administrador",
        GovernanceWords::NotAdmittedHarness => {
            "Esta instancia no ofrece esta aplicación; un administrador puede habilitarla."
        },
        GovernanceWords::NotAdmittedExtension => {
            "Esta instancia no tiene la extensión de gobernanza; un administrador puede habilitarla."
        },
        GovernanceWords::CmdFix => "Resolver el problema de sincronización",
        GovernanceWords::CmdInstance => "Mostrar la instancia",
        GovernanceWords::CmdAsk => "Solicitar acceso a la decisión seleccionada",
        GovernanceWords::CmdRule => "Abrir la regla seleccionada",
        GovernanceWords::CmdRules => "Abrir las reglas de permisos",
        GovernanceWords::CmdDecision => "Abrir la decisión seleccionada",
        GovernanceWords::CmdThisDecision => "Abrir esta decisión",
        GovernanceWords::CmdRetry => "Recargar la gobernanza",
        GovernanceWords::Search => "Buscar decisiones",
        GovernanceWords::SearchHint => "Una herramienta, una ruta o una regla",
        GovernanceWords::Filters => "Mostrar",
        GovernanceWords::FilterAll => "Todas",
        GovernanceWords::FilterSession => "Esta sesión",
        GovernanceWords::ColOutcome => "Resultado",
        GovernanceWords::ColCall => "Llamada",
        GovernanceWords::ColRule => "Regla",
        GovernanceWords::ColWhen => "Cuándo",
        GovernanceWords::NoMatches => "Ninguna decisión coincide.",
        GovernanceWords::CmdClearSearch => "Borrar la búsqueda de decisiones",
        GovernanceWords::CmdShowAll => "Mostrar todas las decisiones",
        GovernanceWords::CmdShowAllowed => "Mostrar las decisiones permitidas",
        GovernanceWords::CmdShowDenied => "Mostrar las decisiones denegadas",
        GovernanceWords::CmdShowSession => "Mostrar las decisiones de esta sesión",
        GovernanceWords::RulesDefault => "Se aplica la configuración de la instancia",
        GovernanceWords::NoDecisionsLine => {
            "Cada llamada a una herramienta del agente se comprueba y aparece aquí."
        },
        GovernanceWords::DecisionsEmpty => "Aún no hay decisiones",
        GovernanceWords::SetBy => "Definida en",
        GovernanceWords::Reason => "Motivo",
    }
}
