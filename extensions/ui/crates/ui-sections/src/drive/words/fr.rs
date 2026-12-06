//! What the Drive section says in French.

use super::DriveSay;

#[must_use]
pub(super) const fn text(key: DriveSay) -> &'static str {
    match key {
        DriveSay::NotChanged => "La modification n'a pas été faite",
        DriveSay::NotUploaded => "Le fichier n'a pas été envoyé",
        DriveSay::NotOpened => "Impossible d'ouvrir ceci",
        DriveSay::NotShared => "Le partage n'a pas été modifié",
        DriveSay::NotCommented => "Le commentaire n'a pas été publié",
        DriveSay::NotRestored => "La révision n'a pas été restaurée",
        DriveSay::NotDownloaded => "Le fichier n'a pas été téléchargé",
        DriveSay::Unreachable => {
            "Aucune instance n'est connectée pour atteindre le Drive. Reconnectez-vous, puis réessayez."
        },
        DriveSay::NameEmpty => "Donnez-lui un nom.",
        DriveSay::NameSeparator => {
            "Un nom ne peut pas contenir de barre oblique. Retirez-la, puis enregistrez à nouveau."
        },
        DriveSay::IntoItself => {
            "Un dossier ne peut pas être déplacé dans lui-même. Choisissez un autre dossier."
        },
        DriveSay::NotText => "Ce fichier n'est pas un texte que cette app peut afficher.",
        DriveSay::FileUnread => "Le fichier choisi n'a pas pu être lu. Choisissez-le à nouveau.",
        DriveSay::NotSaved => {
            "Le fichier n'a pas pu être écrit à cet endroit. Choisissez un autre emplacement."
        },
        DriveSay::MissingFile => {
            "Le contenu de ce fichier est absent de l'instance. Un administrateur doit le restaurer."
        },
        DriveSay::CopyOf => "Copie de {{name}}",
        DriveSay::WithheldHere => "{{what}} n'est pas encore disponible sur cet appareil.",
        DriveSay::CanUpload => "L'envoi d'un fichier",
        DriveSay::CanPageView => "La vue en page d'un document bureautique",
        DriveSay::CanNewDocument => "La création d'un document",
        DriveSay::CanClipboard => "La copie dans le presse-papiers",
        DriveSay::CanSharing => "Le partage",
        DriveSay::CanRevisions => "L'historique des révisions",
        DriveSay::CanComments => "Les commentaires",
        DriveSay::CanDownload => "Le téléchargement d'un fichier",
        DriveSay::FactAccess => "Accès",
        DriveSay::FactFolder => "Dossier",
        DriveSay::FactUpdated => "Modifié",
        DriveSay::FactComments => "Commentaires",
        DriveSay::CommentsCount => "{{open}} ouverts, {{resolved}} résolus",
        DriveSay::LevelView => "Peut voir",
        DriveSay::LevelComment => "Peut commenter",
        DriveSay::LevelEdit => "Peut modifier",
        DriveSay::LevelShare => "Peut partager",
        DriveSay::LevelOwn => "Propriétaire",
    }
}
