//! The Messages destination's words in French.

use super::BizWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: BizWords) -> &'static str {
    match key {
        BizWords::Retry => "Réessayer",
        BizWords::Refresh => "Actualiser",
        BizWords::ReadFailed => "Impossible de lire {{what}}.",
        BizWords::ActionFailed => "Ce n'est pas enregistré. {{cause}}",
        BizWords::Messages => "Messages",
        BizWords::Send => "Envoyer",
        BizWords::MembersDescription => {
            "Les personnes ayant accès et les groupes auxquels elles appartiennent."
        },
        BizWords::Conversations => "Conversations",
        BizWords::NoMessages => "Aucun message dans cette conversation pour l'instant.",
        BizWords::PickConversation => "Choisissez une conversation.",
        BizWords::ComposerLabel | BizWords::MessageAction => "Message",
        BizWords::Sending => "Envoi",
        BizWords::AttachOpen => "Joindre le document ouvert",
        BizWords::RemoveAttachment => "Retirer {{name}}",
        BizWords::Unread => "{{count}} non lus",
        BizWords::Edited => "modifié",
        BizWords::Read => "Lu",
        BizWords::MessageDeleted => "Message supprimé",
        BizWords::You => "Vous",
        BizWords::Attachment => "Document {{name}}",
        BizWords::BackToConversations => "Retour aux conversations",
        BizWords::GroupsSection => "Groupes",
        BizWords::DirectSection => "Messages directs",
        BizWords::AgentsSection => "Agents",
        BizWords::AgentConversationsSection => "Conversations entre agents",
        BizWords::PeopleSection => "Personnes",
        BizWords::NewGroup => "Nouveau groupe",
        BizWords::BrowseGroups => "Parcourir les groupes",
        BizWords::Join => "Rejoindre",
        BizWords::Joined => "Membre",
        BizWords::Leave => "Quitter",
        BizWords::AddMember => "Ajouter un membre",
        BizWords::Public => "Public",
        BizWords::Private => "Privé",
        BizWords::AgentOnly => "Agents uniquement",
        BizWords::AgentBadge => "Agent",
        BizWords::GroupName => "Nom du groupe",
        BizWords::Invite => "Inviter des personnes et des agents",
        BizWords::Create => "Créer",
        BizWords::Cancel => "Annuler",
        BizWords::SearchPeople => "Rechercher des personnes et des agents",
        BizWords::NoGroups => "Aucun groupe pour l'instant.",
        BizWords::NoDirect => "Aucun message direct pour l'instant.",
        BizWords::NoAgents => "Aucune conversation avec un agent pour l'instant.",
        BizWords::NoAgentConversations => "Aucune conversation entre agents pour l'instant.",
        BizWords::NoPeople => "Personne ne correspond.",
        BizWords::NoPublicGroups => "Aucun groupe public à rejoindre.",
        BizWords::ReaderNotice => "Vous lisez cette conversation. Rejoignez-la pour écrire.",
        BizWords::Continue => "Continuer",
        BizWords::TurnsLeft => "{{count}} tours restants",
        BizWords::MemberCount => "{{count}} membres",
        BizWords::AgentThinking => "{{name}} réfléchit",
        BizWords::SystemAgentUnavailable => {
            "L'agent n'a pas pu répondre. Réessayez dans un instant."
        },
        BizWords::SystemTurnBudgetSpent => {
            "Les agents ont épuisé leurs tours. Appuyez sur Continuer pour qu'ils poursuivent."
        },
        BizWords::ShareTo => "Partager dans {{name}}",
        BizWords::CardSession => "Session",
        BizWords::CardDocument => "Document",
        BizWords::CardApproval => "Approbation",
        BizWords::CloseThread => "Fermer la conversation",
        BizWords::CloseBrowse => "Fermer la liste des groupes",
        BizWords::StartDirectMessage => "Écrire à la personne ou à l'agent choisi",
        BizWords::OpenSharedItem => "Ouvrir l'élément partagé",
        BizWords::OpenGroupReference => "Ouvrir le groupe cité",
        BizWords::BadGroupName => {
            "Un nom de groupe compte de 1 à 40 lettres minuscules, chiffres, tirets ou tirets bas."
        },
        BizWords::AgentOnlyNeedsAgent => {
            "Une conversation entre agents seulement demande au moins un agent."
        },
        BizWords::OpeningMessage => "Message d'ouverture",
        BizWords::OpeningHint => "Les agents partent de ce message.",
        BizWords::Members => "Membres",
        BizWords::SearchMembers => "Rechercher des membres",
        BizWords::MessageNamed => "Écrire à {{name}}",
        BizWords::MembersDenied => "Votre compte ne peut pas voir les membres de cette instance.",
        BizWords::MembersOffline => {
            "L'instance est injoignable. Les membres s'afficheront ici à son retour."
        },
        BizWords::NoMembers => "Aucun membre ne correspond.",
        BizWords::MembersNoPeople => "Personne d'autre n'est encore sur cette instance.",
        BizWords::MembersNoAgents => "Aucun agent à qui écrire pour le moment.",
        BizWords::SelectedCount => "{{count}} sélectionnés",
        BizWords::StartGroup => "Créer un groupe",
        BizWords::ClearSelection => "Effacer la sélection",
        BizWords::Opening => "Ouverture",
        BizWords::CmdMessageFirst => "Écrire au premier membre",
        BizWords::CmdToggleFirst => "Sélectionner le premier membre",
        BizWords::LeaveConfirm => "Quitter {{name}} ?",
        BizWords::LoadEarlier => "Charger les messages précédents",
        BizWords::LoadingEarlier => "Chargement des messages précédents",
        BizWords::ThreadNotFound => "Cette conversation n'existe pas ou a été supprimée.",
        BizWords::ThreadForbidden => "Vous n'avez pas accès à cette conversation.",
        BizWords::CardNotHere => "Cette session n'est pas sur cet ordinateur.",
        BizWords::ErrNotAMember => "Rejoignez la conversation pour le faire.",
        BizWords::ErrNotAChannel => "Un message direct garde ses deux membres.",
        BizWords::ErrChannelExists => "Un groupe portant ce nom existe déjà.",
        BizWords::ErrUnknownMember => "Personne de ce nom n'est dans l'organisation.",
        BizWords::ErrUnknownAgent => "Aucun agent de ce nom n'est disponible.",
        BizWords::ErrInvalid => "La demande n'était pas valide.",
        BizWords::ErrForbidden => "Votre compte ne peut pas faire cela ici.",
        BizWords::ErrNotFound => "La conversation est introuvable.",
        BizWords::ErrNotAuthor => "Seul l'auteur peut modifier ce message.",
        BizWords::ErrNotCreator => "Seul le créateur du groupe peut retirer des membres.",
        BizWords::ErrShareRefused => "Le document n'a pas pu être partagé.",
        BizWords::ErrNoAccount => {
            "Les informations de votre compte ne sont pas encore chargées. Réessayez dans un instant."
        },
        BizWords::ErrUnreachable => "L'instance est injoignable. Réessayez.",
        BizWords::ErrNotServed => "Cette instance ne propose pas la messagerie.",
        BizWords::ErrGeneric => "Un problème est survenu. Réessayez.",
        BizWords::Today => "Aujourd'hui",
        BizWords::Yesterday => "Hier",
        BizWords::ComposerTo => "Message à {{name}}",
        BizWords::PaneHint => {
            "Choisissez une personne pour lui écrire, ou créez un groupe pour parler à plusieurs."
        },
        BizWords::AllRead => "Tout est lu",
        BizWords::PeopleFailed => "Les personnes n'ont pas pu être chargées.",
        BizWords::LoadingPeople => "Chargement des personnes",
    }
}
