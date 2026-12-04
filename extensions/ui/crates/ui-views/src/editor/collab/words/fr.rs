//! The live session's words in French.

use super::CollabWords;

#[must_use]
pub(super) const fn text(key: CollabWords) -> &'static str {
    match key {
        CollabWords::Connecting => "Connexion au document en direct",
        CollabWords::Saved => "Enregistré",
        CollabWords::Saving => "Enregistrement…",
        CollabWords::Unsaved => "Modifications non enregistrées",
        CollabWords::Contended => {
            "D’autres enregistrent aussi : vos modifications suivent dans un instant"
        },
        CollabWords::CatchingUp => "Mise à jour…",
        CollabWords::Reconnecting => "Reconnexion…",
        CollabWords::Offline => "Hors ligne",
        CollabWords::OfflineWaiting => {
            "Hors ligne : {{count}} modifications attendent d’être envoyées"
        },
        CollabWords::Refused => "Modification refusée : rechargé",
        CollabWords::RefusedCause => {
            "Le serveur a refusé votre dernière modification ; le document a été rechargé sans elle."
        },
        CollabWords::AccessChanged => {
            "Votre accès a changé ; les modifications non envoyées n’ont pas été conservées"
        },
        CollabWords::AccessChangedCause => {
            "Pendant votre absence, votre accès à ce document a changé et ne permet plus de le modifier."
        },
        CollabWords::Revoked => "Accès retiré",
        CollabWords::RevokedCause => {
            "Vous n’avez plus accès à ce document. Les modifications non enregistrées n’ont pas été conservées."
        },
        CollabWords::Unavailable => "La modification n’est pas disponible avec cette connexion.",
        CollabWords::UnavailableCause => {
            "Connectez-vous avec votre compte pour modifier ce document ici. Vous pouvez continuer à le lire en attendant."
        },
        CollabWords::SignIn => "Se connecter avec votre compte",
        CollabWords::ReadOnly => "Vous pouvez lire ce document, pas le modifier.",
        CollabWords::CommentOnly => "Vous pouvez commenter ce document, pas le modifier.",
        CollabWords::TryNow => "Réessayer",
        CollabWords::HereNow => "Ici maintenant : {{names}}",
        CollabWords::MoreHere => "+{{count}}",
        CollabWords::Editing => "modifie",
        CollabWords::Commenting => "commente",
        CollabWords::Viewing => "consulte",
        CollabWords::Face => "{{name}} ({{state}})",
        CollabWords::FacePlace => "{{name}} ({{state}}), à « {{place}} »",
        CollabWords::Assistant => "Claude Code pour {{name}}",
        CollabWords::CaretHere => "{{name}} est ici",
        CollabWords::CmdRetry => "Se reconnecter maintenant au document en direct",
        CollabWords::CmdFollow => "Aller là où se trouve cette personne dans le document",
        CollabWords::CmdSignIn => {
            "Se connecter avec votre compte pour modifier ce document"
        },
    }
}
