//! The working pane's words in French.

use super::WorkWords;

#[must_use]
pub(super) const fn text(key: WorkWords) -> &'static str {
    match key {
        WorkWords::WorkPane => "Volet de travail",
        WorkWords::Back => "Retour",
        WorkWords::Forward => "Suivant",
        WorkWords::ClosePane => "Fermer le volet de travail",
        WorkWords::AskAbout => "Poser une question à ce sujet",
        WorkWords::OpenInPane => "Ouvrir dans le volet de travail",
        WorkWords::Empty => {
            "Ouvrez un document, un fait, une décision ou une modification : il s'affiche ici, à côté de la conversation."
        },
        WorkWords::EmptyTitle => "Rien d'ouvert ici",
        WorkWords::WorkingOn => "En cours :",
        WorkWords::ShowInPane => "L'affiche dans le volet de travail",
        WorkWords::BackToConversation => "Retour à la conversation",
        WorkWords::ShowSidebar => "Afficher la barre latérale",
        WorkWords::HideSidebar => "Masquer la barre latérale",
        WorkWords::ShowPane => "Afficher le volet de travail",
        WorkWords::HidePane => "Masquer le volet de travail",
        WorkWords::ResizeSidebar => "Redimensionner la barre latérale",
        WorkWords::ResizePane => "Redimensionner le volet de travail",
        WorkWords::CmdTogglePane => "Visibilité du volet de travail",
        WorkWords::CmdBack => "Retour dans le volet de travail",
        WorkWords::CmdForward => "Suivant dans le volet de travail",
        WorkWords::CmdClearBinding => "Arrêter de travailler sur le sujet",
        WorkWords::Inbox => "Boîte de réception",
        WorkWords::Drive => "Drive",
        WorkWords::Brain => "Brain",
        WorkWords::Governance => "Gouvernance",
        WorkWords::Messages => "Messages",
        WorkWords::Members => "Membres",
        WorkWords::SessionDetails => "Détails de la session",
        WorkWords::Chat => "Discussion",
        WorkWords::Proposals => "Modifications proposées",
        WorkWords::Reload => "Recharger",
        WorkWords::ChangedLines => "Lignes modifiées",
        WorkWords::OpenNamed => "Ouvrir {{name}}",
        WorkWords::WorkingOnTitle => "En cours : {{title}}",
        WorkWords::StopWorkingOn => "Arrêter de travailler sur {{title}}",
        WorkWords::ProposedOne => "{{count}} modification proposée",
        WorkWords::ProposedOther => "{{count}} modifications proposées",
        WorkWords::AuthorAgent => "{{name}} (agent), {{opened}}",
        WorkWords::Author => "{{name}}, {{opened}}",
        WorkWords::ChangeFrom => "Modification proposée par {{name}}",
        WorkWords::Inserted => "Ajouté : {{text}}",
        WorkWords::Deleted => "Supprimé : {{text}}",
        WorkWords::Unchanged => "Inchangé : {{text}}",
    }
}
