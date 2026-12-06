//! Knowledge's words in French.

use super::KnowledgeWords;

#[must_use]
pub(super) const fn text(key: KnowledgeWords) -> &'static str {
    match key {
        KnowledgeWords::Knowledge => "Connaissances",
        KnowledgeWords::Description => {
            "Documents de référence conservés dans le Drive : un dossier par sujet, un document par langue."
        },
        KnowledgeWords::Back => "Retour au Brain",
        KnowledgeWords::AllFolders => "Tous les dossiers",
        KnowledgeWords::Tree => "Dossiers de connaissances",
        KnowledgeWords::Loading => "Chargement des dossiers de connaissances",
        KnowledgeWords::EmptyTitle => "Aucun dossier de connaissances pour l'instant",
        KnowledgeWords::EmptyLine => {
            "Un dossier de connaissances est un dossier du Drive contenant un document par langue, nommé par exemple guide.en.md ou guide.fr.md."
        },
        KnowledgeWords::EmptyFolder => "Ce dossier n'a encore aucun document à lire.",
        KnowledgeWords::DeniedTitle => "Pas d'accès aux connaissances",
        KnowledgeWords::Denied => "Votre compte ne peut pas lire ces dossiers du Drive.",
        KnowledgeWords::NextDenied => "Demandez l'accès à la personne qui partage le dossier.",
        KnowledgeWords::DocumentDenied => "Vous ne pouvez pas lire ce document.",
        KnowledgeWords::Unavailable => "Connaissances indisponibles",
        KnowledgeWords::NextLoad => "Vérifiez la connexion, puis réessayez.",
        KnowledgeWords::Retry => "Réessayer",
        KnowledgeWords::Choose => "Choisissez un dossier pour lire son document.",
        KnowledgeWords::DocLoading => "Chargement du document",
        KnowledgeWords::Document => "Document",
        KnowledgeWords::NotTranslated => "Pas encore traduit en {{wanted}} ; affiché en {{shown}}.",
        KnowledgeWords::Languages => "Langues : {{list}}",
        KnowledgeWords::Access => "Accès",
        KnowledgeWords::YourAccess => "Votre accès : {{level}}",
        KnowledgeWords::NoLevel => "Votre niveau d'accès n'est pas indiqué.",
        KnowledgeWords::ReadOnly => {
            "Seule une personne pouvant partager ce dossier peut modifier qui y a accès."
        },
        KnowledgeWords::ManageAccess => "Gérer l'accès dans le Drive",
        KnowledgeWords::Person => "{{name}}, {{level}}",
        KnowledgeWords::Through => "{{name}}, {{level}}, via un dossier parent",
        KnowledgeWords::Truncated => "Le document continue dans le Drive.",
        KnowledgeWords::NodeLabel => "{{name}}, {{languages}}",
        KnowledgeWords::LanguageEn => "anglais",
        KnowledgeWords::LanguageEs => "espagnol",
        KnowledgeWords::LanguageFr => "français",
        KnowledgeWords::CmdOpen => "Ouvrir les dossiers de connaissances",
        KnowledgeWords::CmdOpenNode => "Ouvrir le dossier sélectionné",
        KnowledgeWords::LanguageNl => "néerlandais",
    }
}
