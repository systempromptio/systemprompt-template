//! The live session's words in Spanish.

use super::CollabWords;

#[must_use]
pub(super) const fn text(key: CollabWords) -> &'static str {
    match key {
        CollabWords::Connecting => "Conectando con el documento en vivo",
        CollabWords::Saved => "Guardado",
        CollabWords::Saving => "Guardando…",
        CollabWords::Unsaved => "Cambios sin guardar",
        CollabWords::Contended => "Otros también están guardando: lo tuyo sigue en un momento",
        CollabWords::CatchingUp => "Poniéndose al día…",
        CollabWords::Reconnecting => "Reconectando…",
        CollabWords::Offline => "Sin conexión",
        CollabWords::OfflineWaiting => "Sin conexión: {{count}} cambios esperan para enviarse",
        CollabWords::Refused => "Cambio rechazado: recargado",
        CollabWords::RefusedCause => {
            "El servidor rechazó tu último cambio, así que el documento se cargó de nuevo sin él."
        },
        CollabWords::AccessChanged => "Tu acceso cambió; los cambios sin enviar no se conservaron",
        CollabWords::AccessChangedCause => {
            "Mientras no estabas, tu acceso a este documento cambió y ya no te permite editar."
        },
        CollabWords::Revoked => "Acceso retirado",
        CollabWords::RevokedCause => {
            "Ya no tienes acceso a este documento. Los cambios aún no guardados no se conservaron."
        },
        CollabWords::Unavailable => "La edición no está disponible con este inicio de sesión.",
        CollabWords::UnavailableCause => {
            "Inicia sesión con tu cuenta para editar este documento aquí. Mientras tanto puedes seguir leyéndolo."
        },
        CollabWords::SignIn => "Iniciar sesión con tu cuenta",
        CollabWords::ReadOnly => "Puedes leer este documento, no editarlo.",
        CollabWords::CommentOnly => "Puedes comentar este documento, no editarlo.",
        CollabWords::TryNow => "Intentar ahora",
        CollabWords::HereNow => "Aquí ahora: {{names}}",
        CollabWords::MoreHere => "+{{count}}",
        CollabWords::Editing => "editando",
        CollabWords::Commenting => "comentando",
        CollabWords::Viewing => "viendo",
        CollabWords::Face => "{{name}} ({{state}})",
        CollabWords::FacePlace => "{{name}} ({{state}}), en «{{place}}»",
        CollabWords::Assistant => "Claude Code para {{name}}",
        CollabWords::CaretHere => "{{name}} está aquí",
        CollabWords::CmdRetry => "Reconectar ahora con el documento en vivo",
        CollabWords::CmdFollow => "Ir a donde está esta persona en el documento",
        CollabWords::CmdSignIn => "Iniciar sesión con tu cuenta para editar este documento",
    }
}
