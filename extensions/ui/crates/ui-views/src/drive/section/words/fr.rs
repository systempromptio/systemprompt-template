//! The Drive section's pages in French.

use super::DriveWords;

#[must_use]
pub(super) const fn text(key: DriveWords) -> &'static str {
    if let Some(word) = head(key) {
        return word;
    }
    if let Some(word) = middle(key) {
        return word;
    }
    tail(key)
}

const fn head(key: DriveWords) -> Option<&'static str> {
    match key {
        DriveWords::Title | DriveWords::Top => Some("Drive"),
        DriveWords::Scopes => Some("Quels documents"),
        DriveWords::Recent => Some("Récents"),
        DriveWords::Mine => Some("Mes fichiers"),
        DriveWords::Shared => Some("Partagés"),
        DriveWords::Search => Some("Rechercher par nom"),
        DriveWords::ClearSearch => Some("Effacer la recherche"),
        DriveWords::BackTo => Some("Retour à {{folder}}"),
        DriveWords::Path => Some("Chemin"),
        DriveWords::SortName | DriveWords::NameLabel => Some("Nom"),
        DriveWords::SortModified => Some("Dernière modification"),
        DriveWords::SortKind => Some("Type"),
        DriveWords::SortBy => Some("Tri : {{key}}"),
        DriveWords::SortTitle => Some("Trier par"),
        DriveWords::New => Some("Nouveau"),
        DriveWords::NewTitle => Some("Ajouter à ce dossier"),
        DriveWords::NewFolder => Some("Nouveau dossier"),
        DriveWords::NewDocument => Some("Nouveau document"),
        DriveWords::NewSheet => Some("Nouvelle feuille de calcul"),
        DriveWords::NewDeck => Some("Nouvelle présentation"),
        DriveWords::Upload => Some("Envoyer un fichier"),
        DriveWords::Uploading => Some("Envoi de {{name}}…"),
        DriveWords::UploadFailed => Some("{{name}} n'a pas été envoyé"),
        DriveWords::Loading => Some("Chargement des documents"),
        DriveWords::EmptyFolder => {
            Some("Ce dossier est vide. Ajoutez un dossier, un document ou un fichier avec Nouveau.")
        },
        DriveWords::EmptyRecent => Some(
            "Rien d'ouvert récemment. Les documents que vous ouvrez ou modifiez apparaissent ici.",
        ),
        DriveWords::EmptyShared => Some("Rien n'est encore partagé avec vous."),
        DriveWords::NoMatches => Some("Aucun nom ne correspond à « {{query}} »."),
        DriveWords::ListFailed => Some("Les documents n'ont pas pu être lus"),
        DriveWords::Offline => Some("Vous êtes hors ligne"),
        DriveWords::Retry => Some("Réessayer"),
        DriveWords::More => Some("Afficher plus"),
        DriveWords::Folder => Some("Dossier"),
        DriveWords::KindMarkdown => Some("Markdown"),
        DriveWords::KindText => Some("Texte"),
        DriveWords::KindWord => Some("Document"),
        DriveWords::KindSlides => Some("Présentation"),
        DriveWords::KindSheet => Some("Feuille de calcul"),
        DriveWords::KindPdf => Some("PDF"),
        DriveWords::KindImage => Some("Image"),
        DriveWords::KindOther => Some("Fichier"),
        DriveWords::OwnedBy => Some("De {{owner}}"),
        DriveWords::Actions => Some("Actions pour {{name}}"),
        _ => None,
    }
}

const fn middle(key: DriveWords) -> Option<&'static str> {
    match key {
        DriveWords::Open => Some("Ouvrir"),
        DriveWords::Rename | DriveWords::RenameTitle => Some("Renommer"),
        DriveWords::Move => Some("Déplacer"),
        DriveWords::Copy => Some("Faire une copie"),
        DriveWords::Share => Some("Partager"),
        DriveWords::Select => Some("Sélectionner"),
        DriveWords::Trash => Some("Mettre à la corbeille"),
        DriveWords::SelectedCount => Some("{{count}} sélectionnés"),
        DriveWords::SelectAll => Some("Tout sélectionner"),
        DriveWords::Done => Some("Terminé"),
        DriveWords::Picked => Some("Sélectionné"),
        DriveWords::Save => Some("Enregistrer"),
        DriveWords::Create => Some("Créer"),
        DriveWords::Cancel | DriveWords::Undo => Some("Annuler"),
        DriveWords::MoveTitle => Some("Déplacer vers"),
        DriveWords::CopyTitle => Some("Copier vers"),
        DriveWords::MoveHere => Some("Déplacer ici"),
        DriveWords::CopyHere => Some("Copier ici"),
        DriveWords::NoFolders => Some("Aucun dossier ici."),
        DriveWords::TrashTitle => Some("Mettre à la corbeille ?"),
        DriveWords::TrashOne => {
            Some("« {{name}} » quittera le Drive. Vous pourrez le remettre juste après.")
        },
        DriveWords::TrashFolder => {
            Some("Le dossier « {{name}} » sera supprimé. C'est irréversible.")
        },
        DriveWords::TrashMany => Some(
            "{{count}} éléments quitteront le Drive. Les dossiers parmi eux sont supprimés définitivement.",
        ),
        DriveWords::Trashed => Some("« {{name}} » mis à la corbeille."),
        DriveWords::Dismiss => Some("Fermer"),
        DriveWords::Comments => Some("Commentaires"),
        DriveWords::CommentsCount => Some("Commentaires ({{count}})"),
        DriveWords::NoComments => {
            Some("Pas encore de commentaires. Écrivez le premier ci-dessous.")
        },
        DriveWords::AddComment => Some("Ajouter un commentaire"),
        DriveWords::Post => Some("Publier"),
        DriveWords::Resolve => Some("Résoudre"),
        DriveWords::Reopen => Some("Rouvrir"),
        DriveWords::Resolved => Some("Résolu"),
        DriveWords::Revisions => Some("Révisions"),
        DriveWords::NoRevisions => Some("Pas encore de révisions."),
        DriveWords::ByAgent => Some("{{name}} (agent)"),
        DriveWords::Restore => Some("Restaurer"),
        DriveWords::RestoreTitle => Some("Restaurer cette révision ?"),
        _ => None,
    }
}

const fn tail(key: DriveWords) -> &'static str {
    match key {
        DriveWords::RestoreBody => {
            "Le document revient à cette révision sous forme d'une nouvelle. Rien n'est perdu."
        },
        DriveWords::Earlier => "Vous lisez une révision antérieure.",
        DriveWords::Latest => "Revenir à la dernière",
        DriveWords::Proposed => "La restauration attend une relecture avant d'être appliquée.",
        DriveWords::DocLoading => "Chargement du document",
        DriveWords::NoPreview => "Ce type de fichier n'a pas d'aperçu ici.",
        DriveWords::EmptyDoc => "Ce document est vide.",
        DriveWords::DocFailed => "Le document n'a pas pu être affiché",
        DriveWords::PageOf => "Vue en page de {{name}}",
        DriveWords::ShareTitle => "Partager « {{name}} »",
        DriveWords::FindPeople => "Ajouter des personnes par nom ou e-mail",
        DriveWords::Find => "Chercher",
        DriveWords::Level => "Accès pour les nouvelles personnes",
        DriveWords::CanView => "Peut consulter",
        DriveWords::CanComment => "Peut commenter",
        DriveWords::CanEdit => "Peut modifier",
        DriveWords::CanShare => "Peut partager",
        DriveWords::Owner => "Propriétaire",
        DriveWords::Add => "Ajouter",
        DriveWords::Invite => "Inviter {{email}}",
        DriveWords::NobodyFound => {
            "Personne ne correspond. Saisissez une adresse e-mail complète pour inviter."
        },
        DriveWords::People => "Personnes ayant accès",
        DriveWords::OnlyOwner => "Seul {{owner}} a accès.",
        DriveWords::Inherited => "Du dossier {{folder}}",
        DriveWords::Remove => "Retirer",
        DriveWords::Invites => "Invitations",
        DriveWords::InviteWaiting => "Pas encore acceptée",
        DriveWords::InviteClaimed => "Acceptée",
        DriveWords::Links => "Liens publics",
        DriveWords::NoLinks => {
            "Aucun lien public. Toute personne ayant un lien peut lire le document."
        },
        DriveWords::CreateLink => "Créer un lien public",
        DriveWords::LinkMade => "Lien créé. Copiez-le maintenant : il n'est affiché qu'une fois.",
        DriveWords::CopyLink => "Copier le lien",
        DriveWords::LinkOpened => "Ouvert {{count}} fois",
        DriveWords::LinkExpires => "Jusqu'au {{date}}",
        DriveWords::Revoke => "Révoquer",
        DriveWords::ShareLoading => "Lecture des accès",
        // Why: every key is answered above; the other two tables own the rest.
        _ => "",
    }
}
