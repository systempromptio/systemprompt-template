//! The cloud chat's words in Spanish.

use super::CloudChatWords;

#[must_use]
pub(super) const fn text(key: CloudChatWords) -> &'static str {
    match key {
        CloudChatWords::Title => "Chat de Cloud",
        CloudChatWords::Back => "Volver a la ejecución",
        CloudChatWords::You => "Tú",
        CloudChatWords::Cloud => "Cloud",
        CloudChatWords::Working => "Trabajando",
        CloudChatWords::Withdrawn => "Retirada antes de que Cloud respondiera",
        CloudChatWords::Withdraw => "Retirar la pregunta",
        CloudChatWords::Draft => "Seguimiento",
        CloudChatWords::DraftHint => "Pide a Cloud que continúe con esta tarea",
        CloudChatWords::Send => "Enviar",
        CloudChatWords::Loading => "Leyendo el chat de la ejecución…",
        CloudChatWords::Empty => "Aún no hay mensajes.",
        CloudChatWords::Waiting => "Esperando a que Cloud esté listo (intento {{attempt}})",
        CloudChatWords::Unavailable => "Cloud no está disponible",
        CloudChatWords::Refused => "Cloud rechazó esta solicitud.",
        CloudChatWords::Unpaid => "Esta cuenta ha agotado su asignación de Cloud.",
        CloudChatWords::Revoked => "Esta cuenta ya no tiene acceso a Cloud.",
        CloudChatWords::Unreachable => "No se pudo contactar con Cloud.",
        CloudChatWords::Withheld => {
            "No hay ninguna instancia aplicada, así que esta ventana no puede contactar con Cloud."
        },
        CloudChatWords::Stranded => "Esta respuesta se detuvo antes de terminar.",
        CloudChatWords::Gone => "Este chat ya no está en la instancia.",
        CloudChatWords::TryAgain => "Reintentar",
        CloudChatWords::CmdBack => "Chat de Cloud: volver a la ejecución",
        CloudChatWords::CmdSend => "Chat de Cloud: enviar el seguimiento",
        CloudChatWords::CmdWithdraw => "Chat de Cloud: retirar la pregunta",
        CloudChatWords::CmdRetry => "Chat de Cloud: reintentar",
    }
}
