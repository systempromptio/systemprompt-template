//! The grouped Settings pages' words in Spanish.

use super::PageWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: PageWords) -> &'static str {
    match key {
        PageWords::SignedInAs => "Sesión iniciada como",
        PageWords::SignedIn => "Sesión iniciada",
        PageWords::Organisation => "Organización",
        PageWords::GroupInstance | PageWords::OnInstance => "Instancia",
        PageWords::Name => "Nombre",
        PageWords::Address => "Dirección",
        PageWords::Sync => "Sincronización",
        PageWords::Synced | PageWords::UpToDate => "Al día",
        PageWords::Syncing => "Sincronizando",
        PageWords::SyncWaiting => "Esperando para sincronizar",
        PageWords::SyncOffline => "Sin conexión",
        PageWords::SyncSignedOut => "Sesión cerrada",
        PageWords::SwitchInstance => "Cambiar de instancia",
        PageWords::SignOut => "Cerrar sesión",
        PageWords::SignOutNote => {
            "Al cerrar sesión se elimina el inicio de sesión de {{device}}. Tus sesiones siguen en la instancia."
        },
        PageWords::DefaultModel => "Modelo predeterminado",
        PageWords::DefaultModelNote => "Cada sesión nueva empieza con este modelo.",
        PageWords::NoModelsOffered => {
            "La instancia no ofrece modelos a esta cuenta; un administrador puede admitir uno."
        },
        PageWords::Agents => "Agentes",
        PageWords::AgentsNote => {
            "El agente con el que empieza un chat nuevo. Cada uno trabaja bajo la política de la instancia."
        },
        PageWords::NoAgentsOffered => "La instancia no ofrece agentes a esta cuenta.",
        PageWords::Servers => "Servidores",
        PageWords::ServersNote => {
            "Los servidores MCP se ejecutan en la instancia o en un ordenador. Se muestran en {{device}}, que no puede iniciarlos ni detenerlos."
        },
        PageWords::NoServersOffered => "La instancia no proporciona servidores MCP.",
        PageWords::OnDevice => "Este dispositivo",
        PageWords::Connecting => "Conectando",
        PageWords::ToolOne => "Conectado, {{count}} herramienta",
        PageWords::ToolOther => "Conectado, {{count}} herramientas",
        PageWords::CouldNotStart => "No se pudo iniciar: {{cause}}",
        PageWords::NeedsSignIn => "Requiere inicio de sesión",
        PageWords::TurnedOff | PageWords::Off => "Desactivado",
        PageWords::Policy => "Política",
        PageWords::SetBy => "Definida por",
        PageWords::Rules => "Reglas",
        PageWords::PolicyNote => {
            "La política bajo la que trabaja {{device}} se define en la instancia y se aplica a cada llamada a una herramienta."
        },
        PageWords::ApprovalHeader => "Cuando no se aplica ninguna regla",
        PageWords::ApprovalAsk => "Preguntar primero",
        PageWords::ApprovalAllow => "Permitir",
        PageWords::ApprovalDeny => "Denegar",
        PageWords::ApprovalNote => "Una llamada que pregunta primero te espera en Aprobaciones.",
        PageWords::Scheme => "Combinación de colores",
        PageWords::SchemeNote => "Sistema sigue la apariencia definida para {{device}}.",
        PageWords::System => "Sistema",
        PageWords::Light => "Claro",
        PageWords::Dark => "Oscuro",
        PageWords::TextSize => "Tamaño de letra",
        PageWords::SizeSmall => "Pequeño",
        PageWords::SizeDefault => "Predeterminado",
        PageWords::SizeLarge => "Grande",
        PageWords::SizeLarger => "Más grande",
        PageWords::SizeLargest => "Muy grande",
        PageWords::Motion => "Movimiento",
        PageWords::MotionReduced => "Reducido",
        PageWords::MotionFull => "Completo",
        PageWords::MotionNote => {
            "Reducido mantiene las animaciones al mínimo; Sistema sigue el ajuste de {{device}}."
        },
        PageWords::Language => "Idioma",
        PageWords::ColourTheme => "Tema de color",
        PageWords::Permission => "Permiso",
        PageWords::Allowed => "Permitido",
        PageWords::NotAllowed => "No permitido",
        PageWords::NotAsked => "Aún sin preguntar",
        PageWords::NotKnown => "Aún desconocido",
        PageWords::AllowPush => "Permitir notificaciones",
        PageWords::OpenSystemSettings => "Abrir los ajustes del sistema",
        PageWords::DeniedNote => {
            "Las notificaciones de la aplicación están desactivadas en los ajustes del sistema de {{device}}."
        },
        PageWords::PermissionNote => {
            "El sistema decide si la aplicación puede notificar en {{device}}."
        },
        PageWords::Push => "Notificaciones push",
        PageWords::PushNote => {
            "Las aprobaciones pendientes, las respuestas y las ejecuciones que terminan llegan a {{device}} cuando la aplicación no está en primer plano."
        },
        PageWords::Categories => "Qué llega",
        PageWords::CatApprovals => "Aprobaciones",
        PageWords::CatReplies => "Respuestas",
        PageWords::CatRuns => "Ejecuciones",
        PageWords::CatMentions => "Menciones",
        PageWords::On => "Activado",
        PageWords::Version => "Versión",
        PageWords::Build => "Compilación",
        PageWords::Core => "Núcleo",
        PageWords::Status => "Estado",
        PageWords::UpdateAvailable => "Actualización disponible",
        PageWords::UpdateRequired => "Actualización necesaria",
        PageWords::MinimumNote => {
            "La instancia necesita la versión {{version}} o posterior en {{device}}."
        },
        PageWords::OpenStore => "Abrir la tienda",
        PageWords::UpdatesNote => {
            "Las versiones nuevas llegan a {{device}} a través de su tienda de aplicaciones."
        },
        PageWords::CopyDiagnostics => "Copiar diagnóstico",
        PageWords::Copied => "Copiado",
        PageWords::CopyNote => {
            "La versión, la compilación, el núcleo y la dirección de la instancia, para una solicitud de soporte. No se copia ninguna credencial."
        },
        PageWords::Licences => "Licencias de código abierto",
        PageWords::Instances => "Instancias",
        PageWords::AddInstance => "Añadir una instancia",
        PageWords::AddressLabel => "Dirección de la instancia",
        PageWords::AddressHint => "acme.example",
        PageWords::Continue => "Continuar",
        PageWords::Cancel => "Cancelar",
        PageWords::SignOutAsk => "¿Cerrar sesión en {{instance}}?",
        PageWords::SignOutBody => {
            "El inicio de sesión se elimina de {{device}}. Vuelve a iniciar sesión para usar la instancia."
        },
        PageWords::SigningOut => "Cerrando sesión",
        PageWords::Loading => "Cargando",
        PageWords::Retry => "Reintentar",
        PageWords::Checked => "{{name}}, elegido",
        PageWords::Fact => "{{name}}: {{value}}",
        PageWords::ApprovalUnknown => {
            "La instancia no indica a {{device}} qué ocurre cuando no se aplica ninguna regla."
        },
    }
}
