//! What the Conversation section says in French.

use super::ConversationSay;

#[must_use]
pub(super) const fn text(key: ConversationSay) -> &'static str {
    match key {
        ConversationSay::WithheldHere => "{{what}} n'est pas disponible sur cet appareil.",
        ConversationSay::CanRename => "Renommer une conversation",
        ConversationSay::CanArchive => "Archiver une conversation",
        ConversationSay::CanDelete => "Supprimer une conversation",
        ConversationSay::CanStop => "Arrêter une réponse",
        ConversationSay::CanCopy => "Copier un message",
        ConversationSay::CanArtifacts => "Ouvrir ce qu'un agent a créé",
        ConversationSay::CanMentions => "Mentionner un document ou une personne",
        ConversationSay::CanAttachments => "Joindre un fichier",
        ConversationSay::CanModels => "Choisir un modèle",
        ConversationSay::CanEffort => "Choisir l'effort",
        ConversationSay::CanCommands => "Les commandes à barre oblique",
        ConversationSay::CanQuestions => "Répondre à la question d'un agent",
        ConversationSay::CanReviews => "Relire les modifications d'un agent",
        ConversationSay::CanRetry => "Redemander la réponse",
        ConversationSay::CanEditResend => "Modifier un message envoyé",
        ConversationSay::CanRevert => "Revenir à un message précédent",
        ConversationSay::Unreachable => "L'instance est injoignable.",
        ConversationSay::Gone => "Cette conversation n'existe plus.",
        ConversationSay::NoAgent => "Aucun agent n'est disponible pour discuter.",
    }
}
