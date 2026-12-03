//! The knowledge pages' words in French.

use super::PhoneKnowledgeWords;

#[must_use]
pub(super) const fn text(key: PhoneKnowledgeWords) -> &'static str {
    match key {
        PhoneKnowledgeWords::Title => "Base de connaissances",
        PhoneKnowledgeWords::Spaces => "Espaces",
        PhoneKnowledgeWords::Loading => "Chargement de la base de connaissances",
        PhoneKnowledgeWords::NoSpaces => "Aucun espace que vous pouvez lire.",
        PhoneKnowledgeWords::Empty => "Aucun document ici.",
        PhoneKnowledgeWords::Failed => "Impossible de lire la base de connaissances.",
        PhoneKnowledgeWords::NotHere => "Indisponible ici",
        PhoneKnowledgeWords::Retry => "Réessayer",
        PhoneKnowledgeWords::Up => "Retour à {{place}}",
        PhoneKnowledgeWords::SpaceKind => "Espace",
        PhoneKnowledgeWords::DocumentKind => "Document",
        PhoneKnowledgeWords::HasPages => "Document avec des pages",
        PhoneKnowledgeWords::ReadThis => "Lire {{title}}",
        PhoneKnowledgeWords::Search => "Rechercher ou demander",
        PhoneKnowledgeWords::Searching => "Recherche en cours",
        PhoneKnowledgeWords::SearchFailed => "La recherche a échoué.",
        PhoneKnowledgeWords::NoHits => "Rien ne correspond à {{query}}.",
        PhoneKnowledgeWords::TextOnly => "Recherche sur le texte seul.",
        PhoneKnowledgeWords::Results => "Résultats",
        PhoneKnowledgeWords::Answer => "Réponse",
        PhoneKnowledgeWords::Asking => "Recherche d'une réponse",
        PhoneKnowledgeWords::NotFound => "Aucune réponse dans les documents que vous pouvez lire.",
        PhoneKnowledgeWords::AnswerFailed => "Impossible de répondre.",
        PhoneKnowledgeWords::Source => "Source {{number}} : {{title}}",
        PhoneKnowledgeWords::Opening => "Ouverture du document",
        PhoneKnowledgeWords::OpenFailed => "Impossible d'ouvrir le document.",
        PhoneKnowledgeWords::BodyEmpty => "Ce document est vide.",
        PhoneKnowledgeWords::Language => "Langue",
        PhoneKnowledgeWords::NewPage => "Nouvelle page",
        PhoneKnowledgeWords::PageTitle => "Titre",
        PhoneKnowledgeWords::NeedTitle => "Donnez un titre à la page.",
        PhoneKnowledgeWords::Create => "Ajouter la page",
        PhoneKnowledgeWords::EditPage => "Modifier",
        PhoneKnowledgeWords::Body => "Texte (Markdown)",
        PhoneKnowledgeWords::Save => "Enregistrer",
        PhoneKnowledgeWords::Bin => "Mettre à la corbeille",
        PhoneKnowledgeWords::BinAsk => "Mettre cette page à la corbeille ?",
        PhoneKnowledgeWords::BinBody => {
            "Elle quitte la base de connaissances avec les pages qu'elle contient. Une personne qui gère l'espace peut la restaurer."
        },
        PhoneKnowledgeWords::Cancel => "Annuler",
        PhoneKnowledgeWords::Actions => "Actions de la page",
    }
}
