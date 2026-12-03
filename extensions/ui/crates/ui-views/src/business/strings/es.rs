//! The Messages destination's words in Spanish.

use super::BizWords;

#[must_use]
pub(super) const fn text(key: BizWords) -> &'static str {
    match key {
        BizWords::Retry => "Reintentar",
        BizWords::Refresh => "Actualizar",
        BizWords::Loading => "Cargando",
        BizWords::ReadFailed => "No se pudo leer {{what}}.",
        BizWords::ActionFailed => "No se guardó. {{cause}}",
        BizWords::Messages => "Mensajes",
        BizWords::Send => "Enviar",
        BizWords::Conversations => "Conversaciones",
        BizWords::NoConversations => "Aún no hay conversaciones.",
        BizWords::NoMessages => "Aún no hay mensajes en esta conversación.",
        BizWords::ComposerLabel => "Mensaje",
        BizWords::Sending => "Enviando",
        BizWords::AttachOpen => "Adjuntar el documento abierto",
        BizWords::RemoveAttachment => "Quitar {{name}}",
        BizWords::Unread => "{{count}} sin leer",
        BizWords::Edited => "editado",
        BizWords::MessageDeleted => "Mensaje eliminado",
        BizWords::You => "Tú",
        BizWords::Attachment => "Documento {{name}}",
        BizWords::BackToConversations => "Volver a las conversaciones",
        BizWords::CmdOpen => "Abrir la primera conversación",
        BizWords::CmdRemoveAttachment => "Quitar el primer adjunto",
    }
}
