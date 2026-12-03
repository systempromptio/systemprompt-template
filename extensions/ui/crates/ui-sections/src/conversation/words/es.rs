//! What the Conversation section says in Spanish.

use super::ConversationSay;

#[must_use]
pub(super) const fn text(key: ConversationSay) -> &'static str {
    match key {
        ConversationSay::WithheldHere => "{{what}} no está disponible en este dispositivo.",
        ConversationSay::CanRename => "Cambiar el nombre de una conversación",
        ConversationSay::CanArchive => "Archivar una conversación",
        ConversationSay::CanDelete => "Eliminar una conversación",
        ConversationSay::CanStop => "Detener una respuesta",
        ConversationSay::CanCopy => "Copiar un mensaje",
        ConversationSay::CanArtifacts => "Abrir lo que creó un agente",
        ConversationSay::CanMentions => "Mencionar un documento o a una persona",
        ConversationSay::CanAttachments => "Adjuntar un archivo",
        ConversationSay::CanModels => "Elegir un modelo",
        ConversationSay::CanEffort => "Elegir el esfuerzo",
        ConversationSay::CanCommands => "Los comandos con barra",
        ConversationSay::CanQuestions => "Responder a la pregunta de un agente",
        ConversationSay::CanReviews => "Revisar los cambios de un agente",
        ConversationSay::CanRetry => "Pedir la respuesta otra vez",
        ConversationSay::CanEditResend => "Editar un mensaje enviado",
        ConversationSay::CanRevert => "Volver a un mensaje anterior",
        ConversationSay::Unreachable => "No se puede conectar con la instancia.",
        ConversationSay::Gone => "Esta conversación ya no existe.",
        ConversationSay::NoAgent => "No hay ningún agente disponible para hablar.",
    }
}
