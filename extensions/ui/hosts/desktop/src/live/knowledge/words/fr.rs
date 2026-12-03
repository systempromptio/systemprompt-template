//! The Brain host side's words in French.

use super::KnowledgeHostWords;

#[must_use]
pub(super) const fn text(key: KnowledgeHostWords) -> &'static str {
    match key {
        KnowledgeHostWords::Title => "Connaissances",
        KnowledgeHostWords::Console => "Console",
        KnowledgeHostWords::Downloading => "Téléchargement de {{name}} : {{percent}} %",
        KnowledgeHostWords::DownloadingBytes => "Téléchargement de {{name}} : {{received}} octets",
        KnowledgeHostWords::CancelDownload => "Annuler le téléchargement",
        KnowledgeHostWords::Unwritable => "Le fichier n'a pas pu être écrit sur cet ordinateur.",
        KnowledgeHostWords::NotCreatedSpace => "L'espace n'a pas été créé",
        KnowledgeHostWords::Access => "Accès",
        KnowledgeHostWords::CloseAccess => "Fermer l'accès",
        KnowledgeHostWords::AddFile => "Ajouter un fichier",
        KnowledgeHostWords::Untitled => "Sans titre",
        KnowledgeHostWords::NewFolder => "Nouveau dossier",
        KnowledgeHostWords::NotChanged => "La base de connaissances n'a pas été modifiée",
        KnowledgeHostWords::NotCreated => "Le document n'a pas été créé",
        KnowledgeHostWords::NotUploaded => "Le fichier n'a pas été ajouté",
        KnowledgeHostWords::NotDownloaded => "Le fichier n'a pas été téléchargé",
        KnowledgeHostWords::LastCopy => "la dernière copie lue",
        KnowledgeHostWords::SignedOut => {
            "Aucune instance connectée. Connectez-vous, puis réessayez."
        },
        KnowledgeHostWords::Offline => {
            "L'instance est injoignable. Vérifiez la connexion, puis réessayez."
        },
        KnowledgeHostWords::Denied => {
            "Vous n'avez pas accès à ceci. Demandez à un gestionnaire de l'espace."
        },
        KnowledgeHostWords::NotFound => "Ce document n'existe plus. L'arborescence a été relue.",
        KnowledgeHostWords::Conflict => {
            "Quelqu'un a enregistré une version plus récente avant vous."
        },
        KnowledgeHostWords::Invalid => {
            "L'instance a refusé la saisie. Vérifiez les champs, puis réessayez."
        },
        KnowledgeHostWords::InvalidMove => "Un document ne peut pas aller là.",
        KnowledgeHostWords::AssetRefused => "L'instance a refusé ce fichier.",
        KnowledgeHostWords::TooLarge => "Le fichier est trop volumineux pour l'instance.",
        KnowledgeHostWords::SearchUnavailable => {
            "La recherche n'est pas disponible sur l'instance pour le moment."
        },
        KnowledgeHostWords::AnswerUnavailable => {
            "Les réponses ne sont pas disponibles sur l'instance pour le moment."
        },
        KnowledgeHostWords::Unreadable => "Le fichier n'a pas pu être lu sur cet ordinateur.",
        KnowledgeHostWords::Failed => {
            "L'instance a répondu de façon inattendue. Réessayez dans un instant."
        },
    }
}
