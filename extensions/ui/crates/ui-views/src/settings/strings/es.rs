//! The settings page's words in Spanish.

use super::Words;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: Words) -> &'static str {
    match key {
        Words::Settings => "Ajustes",
        Words::Sections => "Secciones de ajustes",
        Words::Back => "Volver a ajustes",
        Words::Saving => "Guardando",
        Words::RolledBack => "Cambio no guardado",
        Words::NextSave => {
            "Se ha restaurado el valor anterior. Vuelve a intentar el cambio o consulta a un administrador."
        },
        Words::Retry => "Reintentar",
        Words::Unavailable => "Ajustes no disponibles",
        Words::Address => "Dirección",
        Words::User => "Sesión iniciada como",
        Words::Organisation => "Organización",
        Words::Switch => "Cambiar de instancia",
        Words::SignOut => "Cerrar sesión",
        Words::ActingTitle => "Actuar en tu nombre en el Drive",
        Words::ActingBadgeOn => "Activo",
        Words::ActingRenewing => "Renovando tu sesión",
        Words::ActingRenew => "Renovar ahora",
        Words::ActingCancel => "Cancelar",
        Words::ActingOn => {
            "La app puede actuar como {{person}} en el Drive hasta las {{time}}. Se renueva sola en segundo plano."
        },
        Words::ActingSoon => {
            "La app puede actuar como {{person}} en el Drive hasta las {{time}}. Renuévala ahora para no tener que parar entonces."
        },
        Words::Fact => "{{name}}: {{value}}",
        Words::DefaultModel => "Modelo predeterminado",
        Words::NoModels => {
            "La instancia no ofrece modelos a esta cuenta; un administrador puede habilitar uno."
        },
        Words::ModelLabel => "{{name}}, {{provider}}",
        Words::Rules => "Reglas",
        Words::NoRules => "Aún no hay reglas; cada llamada a una herramienta pregunta antes.",
        Words::Remove => "Quitar regla",
        Words::AddTitle => "Nueva regla",
        Words::Permission => "Permiso",
        Words::PermissionHint => "Una herramienta, como bash, edit o webfetch",
        Words::Pattern => "Patrón",
        Words::PatternHint => "A qué se aplica, como git * o * para todas las llamadas",
        Words::Action => "Acción",
        Words::Add => "Añadir regla",
        Words::PermissionEmpty => {
            "Indica la herramienta a la que se aplica la regla, como bash o edit."
        },
        Words::PermissionSpaces => {
            "Un permiso es una sola palabra; quita los espacios, como en webfetch."
        },
        Words::PatternEmpty => "Indica qué cubre la regla, o escribe * para todas las llamadas.",
        Words::Duplicate => {
            "Ya existe una regla para {{permission}} {{pattern}}; cambia su acción en la lista."
        },
        Words::RuleLabel => "{{action}}: {{scope}}, {{source}}",
        Words::Servers => "Servidores MCP",
        Words::NoServers => "No hay servidores MCP configurados para este proyecto.",
        Words::DefaultAgent => "Agente predeterminado",
        Words::Subagents => "Subagentes",
        Words::NoAgents => "No hay agentes disponibles en este proyecto.",
        Words::Skills => "Habilidades",
        Words::NoSkills => "No hay habilidades instaladas.",
        Words::NoDescription => "Sin descripción",
        Words::SourceInstance => "Instancia",
        Words::SourceProject => "Proyecto",
        Words::SourceBuiltIn => "Integrado",
        Words::Connecting => "Conectando",
        Words::ConnectedOne => "Conectado, {{count}} herramienta",
        Words::ConnectedOther => "Conectado, {{count}} herramientas",
        Words::CouldNotStart => "No se pudo iniciar",
        Words::NeedsSignIn => "Requiere iniciar sesión",
        Words::TurnedOff => "Desactivado",
        Words::ServerFailed => "{{state}}: {{cause}}",
        Words::Listed => "{{name}}, {{source}}, {{what}}",
        Words::Push => "Notificaciones push",
        Words::PushAbout => "Aprobaciones pendientes, respuestas y ejecuciones que terminan",
        Words::NoPush => "Este dispositivo no recibe notificaciones de la aplicación.",
        Words::Search => "Buscar atajos",
        Words::SearchHint => "Filtra por acción o tecla",
        Words::NoMatch => "Ningún atajo coincide.",
        Words::ShortcutLabel => "{{action}}: {{keys}}",
        Words::Version => "Versión",
        Words::Build => "Compilación",
        Words::Core => "Núcleo",
        Words::Copy => "Copiar diagnóstico",
        Words::CmdSignOut => "Cerrar sesión en esta instancia",
        Words::CmdModel => "Usar el modelo seleccionado como predeterminado",
        Words::CmdAgent => "Usar el agente seleccionado como predeterminado",
        Words::CmdAction => "Elegir la acción de la nueva regla",
        Words::CmdAdd => "Añadir la regla de permiso",
        Words::CmdRemove => "Quitar la regla seleccionada",
        Words::CmdTheme => "Cambiar la combinación de colores",
        Words::CmdBrand => "Cambiar la marca",
        Words::CmdRetry => "Recargar ajustes",
        Words::CmdBack => "Volver a la lista de ajustes",
        Words::CmdOpen => "Abrir ajustes",
        Words::ManagedPolicy => {
            "Definida por la política de la instancia, así que no se puede quitar aquí"
        },
        Words::ManagedProject => "Definida en el archivo de ajustes del proyecto; cámbiala allí",
        Words::ManagedUser => "Escrita como lista en tu archivo de ajustes; cámbiala allí",
        Words::ManagedDefault => "Integrada, así que no se puede quitar",
        Words::GroupWindow => "Ventana",
        Words::GroupConversation => "Conversación",
        Words::GroupComposer => "Redacción",
        Words::GroupBrain => "Brain",
        Words::GroupDrive => "Drive",
        Words::GroupGovernance => "Gobernanza",
        Words::GroupInbox => "Bandeja de entrada",
        Words::GroupSignIn => "Inicio de sesión",
        Words::GroupApprovals => "Aprobaciones",
        Words::GroupAgents => "Agentes",
        Words::GroupStartRun => "Iniciar una ejecución",
        Words::GroupCancelRun => "Cancelar una ejecución",
        Words::GroupSchedules => "Programaciones",
        Words::GroupArtifact => "Artefacto",
    }
}
