//! The open document's words in French.

use super::WorkspaceWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: WorkspaceWords) -> &'static str {
    match key {
        WorkspaceWords::Workspace => "Document ouvert",
        WorkspaceWords::Bar => "Outils du document",
        WorkspaceWords::Outline => "Sommaire",
        WorkspaceWords::ShowOutline => "Afficher le sommaire",
        WorkspaceWords::HideOutline => "Masquer le sommaire",
        WorkspaceWords::ResizeOutline => "Redimensionner le sommaire",
        WorkspaceWords::ShowMarks => "Afficher les commentaires sur le document",
        WorkspaceWords::Present => "Présenter",
        WorkspaceWords::ExitPresent => "Quitter la présentation",
        WorkspaceWords::Share => "Partager",
        WorkspaceWords::ShareLevel => {
            "Votre accès ne vous permet pas de partager ce document : son propriétaire le peut."
        },
        WorkspaceWords::Download => "Télécharger",
        WorkspaceWords::Mode => "Mode",
        WorkspaceWords::ModeRead => "Lecture",
        WorkspaceWords::ModeEdit => "Modifier",
        WorkspaceWords::EditLater => {
            "Ce type de fichier n’a pas d’éditeur ici. Vous pouvez le lire et le commenter."
        },
        WorkspaceWords::EditLevel => {
            "Votre accès vous permet de lire ce document : son propriétaire peut vous permettre de le modifier."
        },
        WorkspaceWords::CmdEdit => "Modifier le document",
        WorkspaceWords::CmdRead => "Lire le document",
        WorkspaceWords::HereNow => "Ici maintenant : {{names}}",
        WorkspaceWords::MoreHere => "+{{count}}",
        WorkspaceWords::Loading => "Chargement du document",
        WorkspaceWords::NextOpen => "Essayez de l’ouvrir à nouveau.",
        WorkspaceWords::ImageLoading => "Affichage de l’image",
        WorkspaceWords::PdfPrevious => "Page précédente",
        WorkspaceWords::PdfNext => "Page suivante",
        WorkspaceWords::PdfPage => "{{page}} / {{count}}",
        WorkspaceWords::PdfPageLoading => "Affichage de la page",
        WorkspaceWords::Unknown => {
            "Ce type de fichier ne s’affiche pas ici. Téléchargez-le pour l’ouvrir."
        },
        WorkspaceWords::Unviewable => {
            "Cet appareil ne peut pas afficher ce fichier ici. Téléchargez-le pour l’ouvrir."
        },
        WorkspaceWords::Empty => "Ce document est vide.",
        WorkspaceWords::MarksHere => "Commentaires ici : {{count}}",
        WorkspaceWords::Details => "Détails",
        WorkspaceWords::History => "Historique",
        WorkspaceWords::NoHistory => "Aucune révision enregistrée pour l’instant.",
        WorkspaceWords::Comments => "Commentaires",
        WorkspaceWords::CommentsLoading => "Chargement des commentaires",
        WorkspaceWords::NextComments => "Rouvrez l’onglet pour réessayer.",
        WorkspaceWords::Filter => "Quels commentaires",
        WorkspaceWords::FilterOpen => "Ouverts ({{count}})",
        WorkspaceWords::FilterResolved => "Résolus ({{count}})",
        WorkspaceWords::NoOpen => {
            "Aucun commentaire ouvert. Sélectionnez du texte dans le document, ou appuyez sur Nouveau commentaire."
        },
        WorkspaceWords::NoResolved => "Aucun commentaire résolu.",
        WorkspaceWords::NewComment => "Nouveau commentaire",
        WorkspaceWords::SendComment => "Envoyer",
        WorkspaceWords::OutlineCurrent => "{{heading}} (vous êtes ici)",
        WorkspaceWords::ReadOnly => {
            "Vous pouvez lire ce document et ses commentaires, pas en écrire."
        },
        WorkspaceWords::PdfNoComments => "Un PDF ne prend pas de commentaires.",
        WorkspaceWords::AnchorOn => "Sur « {{quote}} »",
        WorkspaceWords::CommentGone => "Ce commentaire n’est plus sur le document.",
        WorkspaceWords::Reply => "Répondre",
        WorkspaceWords::ReplyField => "Répondez, ou mentionnez @Agent",
        WorkspaceWords::SendReply => "Envoyer",
        WorkspaceWords::CancelReply => "Annuler",
        WorkspaceWords::Resolve => "Résoudre",
        WorkspaceWords::Reopen => "Rouvrir",
        WorkspaceWords::Resolved => "Résolu",
        WorkspaceWords::NextThread => "Réessayez dans un instant.",
        WorkspaceWords::CmdBack => "Revenir au Drive",
        WorkspaceWords::CmdOutline => "Afficher ou masquer le sommaire",
        WorkspaceWords::CmdMarks => "Afficher ou masquer les commentaires sur le document",
        WorkspaceWords::CmdDrawer => "Afficher ou masquer le panneau latéral",
        WorkspaceWords::CmdHeading => "Aller à ce titre",
        WorkspaceWords::CmdPresent => "Présenter le document en plein écran",
        WorkspaceWords::CmdExitPresent => "Quitter la présentation",
        WorkspaceWords::CmdShare => "Partager ce document",
        WorkspaceWords::CmdDownload => "Télécharger ce document",
        WorkspaceWords::CmdExportPdf => "Exporter ce document en PDF",
        WorkspaceWords::CmdExportMarkdown => "Exporter ce document en Markdown",
        WorkspaceWords::CmdAskAgent => "Demander à l'agent à propos de ce document",
        WorkspaceWords::CmdNameMenu => "Afficher ou masquer le menu du nom du document",
        WorkspaceWords::CmdOpenInfo => "Afficher les détails de ce document",
        WorkspaceWords::CmdOpenComments => "Afficher les commentaires de ce document",
        WorkspaceWords::CmdOpenVersions => "Afficher l'historique de ce document",
        WorkspaceWords::CmdOpenProposals => "Afficher les modifications en attente sur ce document",
        WorkspaceWords::CmdOpenChats => "Afficher les conversations liées à ce document",
        WorkspaceWords::CmdPrevious => "Aller à la page précédente",
        WorkspaceWords::CmdNext => "Aller à la page suivante",
        WorkspaceWords::CmdNewComment => "Commenter le document",
        WorkspaceWords::CmdSendComment => "Envoyer le commentaire",
        WorkspaceWords::CmdOpenThread => "Afficher ce commentaire",
        WorkspaceWords::CmdReplyTo => "Répondre à ce commentaire",
        WorkspaceWords::CmdSendReply => "Envoyer la réponse",
        WorkspaceWords::CmdCancelReply => "Abandonner la réponse",
        WorkspaceWords::CmdResolve => "Résoudre ce commentaire",
        WorkspaceWords::CmdRestore => "Restaurer cette version",
        WorkspaceWords::CmdReopen => "Rouvrir ce commentaire",
        WorkspaceWords::CmdShowOpen => "Afficher les commentaires ouverts",
        WorkspaceWords::CmdShowResolved => "Afficher les commentaires résolus",
        WorkspaceWords::CmdOpenOutline => "Ouvrir le sommaire sur la page",
        WorkspaceWords::CmdCloseOutline => "Fermer le sommaire sur la page",
        WorkspaceWords::CmdSelectThread => "Sélectionner ce fil de commentaires",
        WorkspaceWords::CmdClosePopup => "Fermer le commentaire",
        WorkspaceWords::PaneMore => "Plus d'actions",
        WorkspaceWords::PaneInfo => "Détails, commentaires et historique",
        WorkspaceWords::OpenInDrive => "Ouvrir dans le Drive",
        WorkspaceWords::CmdOpenInDrive => "Ouvrir le document dans la page Drive",
        WorkspaceWords::CmdMore => "Afficher plus d'actions du document",
        WorkspaceWords::CmdCloseMore => "Fermer les autres actions du document",
        WorkspaceWords::Saved => "Enregistré",
        WorkspaceWords::Saving => "Enregistrement",
        WorkspaceWords::Unsaved => "Pas encore enregistré",
        WorkspaceWords::Offline => "Hors ligne : {{count}} en attente",
        WorkspaceWords::AccessChanged => "Votre accès a changé",
        WorkspaceWords::Proposals => "Propositions",
        WorkspaceWords::NoProposals => "Aucune modification n’attend sur ce document.",
        WorkspaceWords::Panels => "Panneaux du document",
        WorkspaceWords::Sharing => "Partage",
        WorkspaceWords::NoSharing => "Le partage n’est pas ouvert sur ce document.",
        WorkspaceWords::Rename => "Renommer",
        WorkspaceWords::Move => "Déplacer",
        WorkspaceWords::Restore => "Restaurer",
        WorkspaceWords::RestoreRevision => "Restaurer la révision {{label}}",
        WorkspaceWords::CmdRename => "Renommer ce document",
        WorkspaceWords::CmdMove => "Déplacer ce document vers un autre dossier",
    }
}
