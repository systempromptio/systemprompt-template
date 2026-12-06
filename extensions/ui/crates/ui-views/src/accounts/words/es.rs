//! The instances views' words in Spanish.

use super::AccountsWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: AccountsWords) -> &'static str {
    match key {
        AccountsWords::ActionFailed => "Eso no funcionó. {{cause}}",
        AccountsWords::Active => "Activa",
        AccountsWords::Add => "Añadir instancia",
        AccountsWords::AddTitle | AccountsWords::CmdAdd => "Añadir una instancia",
        AccountsWords::AddBody => {
            "Escribe la dirección de la instancia. Se añade a tu lista al iniciar sesión; tú decides cuándo activarla."
        },
        AccountsWords::Cancel => "Cancelar",
        AccountsWords::Connect | AccountsWords::SignIn => "Iniciar sesión",
        AccountsWords::Description => {
            "Tus skills, agentes, servidores y reglas vienen de la instancia activa. Inicia sesión en las que necesites; solo una está activa a la vez."
        },
        AccountsWords::Dismiss => "Descartar",
        AccountsWords::Empty => "Aún no hay instancias. Añade una para empezar.",
        AccountsWords::ExpiryTitle => "Tu sesión termina pronto",
        AccountsWords::ExpiryBody => {
            "Los chats y el Drive pueden actuar en tu nombre hasta las {{time}}. Renueva ahora para que no se detengan."
        },
        AccountsWords::LapseExpired => "Tu inicio de sesión caducó",
        AccountsWords::LapseRevoked => "La instancia ya no acepta este inicio de sesión",
        AccountsWords::LapseRefused => "La instancia rechazó el inicio de sesión",
        AccountsWords::LapseSessionEnded => "Tu sesión caducó",
        AccountsWords::List | AccountsWords::PillMenu | AccountsWords::Title => "Instancias",
        AccountsWords::MakeActive => "Activar",
        AccountsWords::Manage => "Gestionar instancias",
        AccountsWords::NotNow => "Ahora no",
        AccountsWords::NoticeRegion => "Hay que iniciar sesión",
        AccountsWords::NoticeExpired => "Tu inicio de sesión en {{label}} ha caducado.",
        AccountsWords::NoticeRevoked => {
            "{{label}} ya no acepta el inicio de sesión de este equipo."
        },
        AccountsWords::NoticeRefused => "{{label}} rechazó tu inicio de sesión.",
        AccountsWords::NoticeSessionEnded => "Tu sesión en {{label}} ha caducado.",
        AccountsWords::NoticeBody => {
            "Los skills, agentes, modelos y el Drive de {{label}} quedan en pausa hasta que vuelvas a iniciar sesión en el navegador."
        },
        AccountsWords::NoticeSessionBody => {
            "Los chats y el Drive de {{label}} esperan hasta que vuelvas a iniciar sesión en el navegador. Las tareas programadas siguen funcionando."
        },
        AccountsWords::Offline => {
            "Estás sin conexión: lo que muestra cada instancia puede no estar al día."
        },
        AccountsWords::OutcomeDenied => "El inicio de sesión se rechazó en el navegador.",
        AccountsWords::OutcomeTimedOut => {
            "El inicio de sesión en el navegador caducó. Inténtalo de nuevo."
        },
        AccountsWords::OutcomeUnreachable => {
            "No se puede contactar con la instancia. Inténtalo de nuevo cuando tengas conexión."
        },
        AccountsWords::OutcomeFailed => "El inicio de sesión no terminó. Inténtalo de nuevo.",
        AccountsWords::PillChecking => "Conectando",
        AccountsWords::PillConnected => "Conectado",
        AccountsWords::PillExpiring => "La sesión termina pronto",
        AccountsWords::PillLabel => "Instancia {{label}}: {{status}}",
        AccountsWords::PillNone => "Sin instancia",
        AccountsWords::PillSignIn => "Inicia sesión",
        AccountsWords::PillSignedOut | AccountsWords::StatusSignedOut => "Sesión cerrada",
        AccountsWords::PillTooOld => "Requiere actualización",
        AccountsWords::PillUnreachable => "Inaccesible",
        AccountsWords::ProbeChecking => "Comprobando la instancia…",
        AccountsWords::ProbeConnecting | AccountsWords::Waiting => {
            "Termina de iniciar sesión en el navegador."
        },
        AccountsWords::ProbeFound => "Se encontró {{host}}. Inicia sesión para añadirla.",
        AccountsWords::ProbeRefused => "La instancia rechazó este dispositivo.",
        AccountsWords::ProbeUnreachable => {
            "No se puede contactar con esta dirección. Revísala y revisa tu conexión."
        },
        AccountsWords::Recheck | AccountsWords::Retry => "Reintentar",
        AccountsWords::Remove => "Quitar",
        AccountsWords::RemoveTitle => "¿Quitar {{label}}?",
        AccountsWords::RemoveBody => {
            "Este dispositivo olvida la instancia y su inicio de sesión. Puedes volver a añadirla más tarde."
        },
        AccountsWords::Rename => "Cambiar nombre",
        AccountsWords::RenameEmpty => "Ponle un nombre a la instancia.",
        AccountsWords::RenameField => "Nombre de la instancia",
        AccountsWords::RenameTaken => "Otra instancia ya tiene ese nombre.",
        AccountsWords::Renew => "Renovar ahora",
        AccountsWords::RowMenu => "Más opciones de {{label}}",
        AccountsWords::MoveUp => "Subir",
        AccountsWords::MoveDown => "Bajar",
        AccountsWords::RowMeta => "{{host}} · {{status}}",
        AccountsWords::Save => "Guardar",
        AccountsWords::SignInAgain => "Volver a iniciar sesión",
        AccountsWords::StatusChecking => "Comprobando…",
        AccountsWords::StatusPersonExpired => {
            "Tu sesión caducó. Las tareas programadas siguen funcionando."
        },
        AccountsWords::StatusSignedIn => "Sesión iniciada",
        AccountsWords::StatusSignedInAs => "Sesión iniciada como {{user}}",
        AccountsWords::StatusTooOld => {
            "La versión {{version}} es demasiado antigua: esta app necesita {{needs}} o posterior"
        },
        AccountsWords::StatusUnreachable => "No se puede contactar con la instancia",
        AccountsWords::SwitchInstance => "Cambiar de instancia",
        AccountsWords::SwitchTo => "Cambiar a {{label}}",
        AccountsWords::Unavailable => "Las instancias no están disponibles ahora",
        AccountsWords::UrlField => "Dirección de la instancia",
        AccountsWords::UrlHint => "Por ejemplo https://acme.systemprompt.io",
        AccountsWords::UrlPlaceholder => "https://",
        AccountsWords::UrlInsecure => "Usa https: http sin cifrar solo sirve para este equipo.",
        AccountsWords::UrlKnown => "Esta instancia ya está en tu lista.",
        AccountsWords::UrlMalformed => "Eso no parece una dirección.",
        AccountsWords::Working => "Trabajando…",
        AccountsWords::CmdCloseAdd => "Cerrar añadir instancia",
        AccountsWords::CmdCheckUrl => "Comprobar la dirección",
        AccountsWords::CmdConnect => "Iniciar sesión en la nueva instancia",
        AccountsWords::CmdActivate => "Activar instancia",
        AccountsWords::CmdSignInAgain => "Volver a iniciar sesión en la instancia",
        AccountsWords::CmdCancelSignIn => "Cancelar el inicio de sesión",
        AccountsWords::CmdRecheck => "Volver a comprobar la instancia",
        AccountsWords::CmdRename => "Cambiar nombre de la instancia",
        AccountsWords::CmdSaveRename => "Guardar nombre",
        AccountsWords::CmdCancelRename => "Cancelar cambio de nombre",
        AccountsWords::CmdMoveUp => "Subir instancia",
        AccountsWords::CmdMoveDown => "Bajar instancia",
        AccountsWords::CmdMenu => "Acciones de la instancia",
        AccountsWords::CmdCloseMenu => "Cerrar acciones",
        AccountsWords::CmdRemove => "Quitar instancia",
        AccountsWords::CmdConfirmRemove => "Confirmar quitar instancia",
        AccountsWords::CmdCancelRemove => "Conservar instancia",
        AccountsWords::CmdRetry => "Recargar instancias",
        AccountsWords::CmdAsk => "Pedir acceso a instancias",
        AccountsWords::CmdPill => "Mostrar menú de instancias",
        AccountsWords::CmdClosePill => "Cerrar menú de instancias",
        AccountsWords::CmdInstances => "Abrir instancias",
        AccountsWords::CmdDismiss => "Descartar aviso de sesión",
        AccountsWords::CmdRenew => "Renovar sesión",
        AccountsWords::CmdNotNow => "Recordármelo más tarde",
        AccountsWords::EmptyTitle => "Todavía no hay instancias",
        AccountsWords::LineSynced => "{{status}} · {{synced}}",
        AccountsWords::SyncedJustNow => "Sincronizada ahora mismo",
        AccountsWords::SyncedMinutes => "Sincronizada hace {{count}} min",
        AccountsWords::SyncedHours => "Sincronizada hace {{count}} h",
        AccountsWords::SyncedAt => "Sincronizada a las {{time}}",
    }
}
