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
        BizWords::AgentBadge => "Agent",
        BizWords::ModeH2h => "De personne à personne",
        BizWords::ModeA2h => "Agent et personne",
        BizWords::ModeA2a => "D'agent à agent",
        BizWords::WrittenBy => "Écrit par {{agent}} pour {{person}}",
        BizWords::MachineNote => {
            "Les deux côtés de cette conversation sont des agents. Vous pouvez la lire et intervenir avec le champ de message."
        },
        BizWords::MachineEarlier => "Afficher {{count}} lignes précédentes",
        BizWords::MachineFewer => "Afficher moins de lignes",
        BizWords::CmdToggleEarlier => "Afficher ou masquer les lignes précédentes des agents",
        BizWords::Members => "Membres",
        BizWords::Search => "Rechercher",
        BizWords::SearchMembers => "Rechercher des membres",
        BizWords::MemberPerson => "Personne",
        BizWords::MemberGuest => "Invité",
        BizWords::MessageAction => "Message",
        BizWords::MessageNamed => "Écrire à {{name}}",
        BizWords::MembersDenied => "Votre compte ne peut pas voir les membres de cette instance.",
        BizWords::MembersOffline => {
            "L'instance est injoignable. Les membres s'afficheront ici à son retour."
        },
        BizWords::NoMembers => "Aucun membre ne correspond.",
        BizWords::SelectedCount => "{{count}} sélectionnés",
        BizWords::StartGroup => "Créer un groupe",
        BizWords::GroupNeedsMore => "Choisissez au moins deux membres pour un groupe.",
        BizWords::ClearSelection => "Effacer la sélection",
        BizWords::LoadMore => "Charger plus",
        BizWords::Opening => "Ouverture",
        BizWords::GroupName => "Nom du groupe",
        BizWords::BadGroupName => {
            "Un nom de groupe compte de 1 à 40 lettres minuscules, chiffres, tirets ou tirets bas."
        },
        BizWords::CmdMessageFirst => "Écrire au premier membre",
        BizWords::CmdToggleFirst => "Sélectionner le premier membre",
    }
}
