//! The Messages destination's words in French.

use super::BizWords;

#[must_use]
pub(super) const fn text(key: BizWords) -> &'static str {
    match key {
        BizWords::Retry => "Réessayer",
        BizWords::Refresh => "Actualiser",
        BizWords::Loading => "Chargement",
        BizWords::ReadFailed => "Impossible de lire {{what}}.",
        BizWords::ActionFailed => "Ce n'est pas enregistré. {{cause}}",
        BizWords::Messages => "Messages",
        BizWords::Send => "Envoyer",
        BizWords::Conversations => "Conversations",
        BizWords::NoConversations => "Aucune conversation pour l'instant.",
        BizWords::NoMessages => "Aucun message dans cette conversation pour l'instant.",
        BizWords::ComposerLabel => "Message",
        BizWords::Sending => "Envoi",
        BizWords::AttachOpen => "Joindre le document ouvert",
        BizWords::RemoveAttachment => "Retirer {{name}}",
        BizWords::Unread => "{{count}} non lus",
        BizWords::Edited => "modifié",
        BizWords::MessageDeleted => "Message supprimé",
        BizWords::You => "Vous",
        BizWords::Attachment => "Document {{name}}",
        BizWords::BackToConversations => "Retour aux conversations",
        BizWords::CmdOpen => "Ouvrir la première conversation",
        BizWords::CmdRemoveAttachment => "Retirer la première pièce jointe",
    }
}
