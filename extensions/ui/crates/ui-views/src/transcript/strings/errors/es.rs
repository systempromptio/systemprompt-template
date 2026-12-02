//! What a reply's error says in Spanish.

use super::ErrorWords;

#[must_use]
pub(super) const fn text(key: ErrorWords) -> &'static str {
    match key {
        ErrorWords::Details => "Detalles",
        ErrorWords::HideDetails => "Ocultar detalles",
        ErrorWords::PolicyTitle => "Bloqueado por la política",
        ErrorWords::NextPolicy => {
            "Pide a un administrador que cambie la política o prueba de otra forma."
        },
        ErrorWords::UnreachableTitle => "Gobernanza inaccesible",
        ErrorWords::NextUnreachable => {
            "El servicio de políticas no respondió, así que no se envió nada. No es culpa tuya: vuelve a intentarlo en un momento."
        },
        ErrorWords::NextGovernanceRefused => {
            "Una regla de gobernanza rechazó esta solicitud. Pide a un administrador que cambie la política o prueba de otra forma."
        },
        ErrorWords::RuleRefused => {
            "La regla {{rule}} rechazó esta solicitud. Pide a un administrador que cambie la política o prueba de otra forma."
        },
        ErrorWords::NotSent => "Mensaje no enviado",
        ErrorWords::NextSend => "Tu mensaje se conserva aquí. Vuelve a enviarlo cuando quieras.",
        ErrorWords::SecretFound => "El análisis de secretos encontró: {{what}}.",
        ErrorWords::SecretFoundIn => "El análisis de secretos encontró: {{what}}, en {{place}}.",
        ErrorWords::AbortedTitle => "Respuesta detenida",
        ErrorWords::AbortedNext => "Envía un mensaje para continuar.",
        ErrorWords::AuthTitle => "Sesión caducada",
        ErrorWords::AuthNext => "Vuelve a iniciar sesión y reinténtalo.",
        ErrorWords::LengthTitle => "Respuesta cortada",
        ErrorWords::LengthNext => "Pide al asistente que continúe.",
        ErrorWords::OverflowTitle => "Conversación demasiado larga",
        ErrorWords::OverflowNext => "Empieza una sesión nueva o compacta esta.",
        ErrorWords::FilterTitle => "Respuesta retenida por el proveedor",
        ErrorWords::FilterNext => "Reformula la petición.",
        ErrorWords::ApiTitle => "Proveedor no disponible",
        ErrorWords::ApiNext => "Reinténtalo en un momento.",
        ErrorWords::UnknownTitle => "Respuesta interrumpida",
        ErrorWords::UnknownNext => "Reintenta el último mensaje.",
    }
}
