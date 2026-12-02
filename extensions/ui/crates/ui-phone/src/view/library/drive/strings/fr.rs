//! The Library's words in French.

use super::LibraryWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: LibraryWords) -> &'static str {
    match key {
        LibraryWords::Title => "Drive",
        LibraryWords::ScopeLabel => "Afficher",
        LibraryWords::Recent => "Récents",
        LibraryWords::Mine => "Les miens",
        LibraryWords::Shared => "Partagés avec moi",
        LibraryWords::Chats => "De cette conversation",
        LibraryWords::Search => "Rechercher par nom",
        LibraryWords::Upload => "Importer",
        LibraryWords::Uploading => "Importation de « {{name}} »…",
        LibraryWords::Refresh => "Actualiser",
        LibraryWords::Loading => "Chargement du Drive",
        LibraryWords::Empty => "Aucun document ici.",
        LibraryWords::NoMatches => "Aucun nom de document ne correspond à « {{query}} ».",
        LibraryWords::ListFailed => "Impossible de lire le Drive.",
        LibraryWords::Retry => "Réessayer",
        LibraryWords::More => "Charger plus de documents",
        LibraryWords::FolderKind => "Dossier",
        LibraryWords::Updated => "Mis à jour le {{date}}",
        LibraryWords::FolderUp => "Revenir à {{folder}}",
        LibraryWords::PaneLabel => "Vue du document",
        LibraryWords::PaneRead => "Document",
        LibraryWords::PaneComments => "Commentaires",
        LibraryWords::PaneShare => "Partage",
        LibraryWords::Opening => "Ouverture du document",
        LibraryWords::Unreadable => "Ce document ne peut pas être affiché sur le téléphone.",
        LibraryWords::BodyFailed => "Impossible d’ouvrir le document.",
        LibraryWords::Previous => "Page précédente",
        LibraryWords::Next => "Page suivante",
        LibraryWords::PageOf => "{{page}} / {{count}}",
        LibraryWords::PageLoading => "Affichage de la page {{page}}",
        LibraryWords::CommentsLoading => "Lecture des commentaires",
        LibraryWords::NoComments => "Pas encore de commentaires.",
        LibraryWords::CommentsFailed => "Les commentaires n'ont pas pu être lus.",
        LibraryWords::Resolved => "Résolu",
        LibraryWords::Reply => "Répondre",
        LibraryWords::ReplyTo => "Réponse à {{author}}",
        LibraryWords::CancelReply => "Annuler",
        LibraryWords::CommentField => "Ajouter un commentaire",
        LibraryWords::Send => "Envoyer",
        LibraryWords::ReadOnly => {
            "Vous pouvez lire ce document et ses commentaires, pas les écrire."
        },
        LibraryWords::PdfNoComments => "Un PDF ne prend pas de commentaires.",
        LibraryWords::Someone => "Quelqu'un",
        LibraryWords::Wrote => "{{author}} a écrit : {{body}}",
        LibraryWords::ShareHint => "Qui peut voir ce document",
        LibraryWords::ShareLoading => "Lecture des accès",
        LibraryWords::ShareFailed => "Impossible de lire qui a accès.",
        LibraryWords::Owner => "Propriétaire",
        LibraryWords::YourAccess => "Votre accès",
        LibraryWords::Inherited => "Depuis {{folder}}",
        LibraryWords::LevelOwn => "Propriétaire",
        LibraryWords::LevelEdit => "Modifier",
        LibraryWords::LevelComment => "Commenter",
        LibraryWords::LevelView => "Consulter",
        LibraryWords::LevelShare => "Partager",
        LibraryWords::CopyLink => "Copier le lien interne",
        LibraryWords::LinkCopied => "Lien interne copié",
        LibraryWords::LinkCopiedHint => "Seules les personnes ayant accès peuvent l'ouvrir",
        LibraryWords::PictureOf => "Image de {{name}}",
        LibraryWords::NotOffered => "Pas encore sur le téléphone",
    }
}
