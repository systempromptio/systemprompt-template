//! Knowledge's words in English.

use super::KnowledgeWords;

#[must_use]
pub(super) const fn text(key: KnowledgeWords) -> &'static str {
    match key {
        KnowledgeWords::Knowledge => "Knowledge",
        KnowledgeWords::Description => {
            "Reference documents kept in the Drive: one folder per topic, one document per language."
        },
        KnowledgeWords::Back => "Back to the Brain",
        KnowledgeWords::AllFolders => "All folders",
        KnowledgeWords::Tree => "Knowledge folders",
        KnowledgeWords::Loading => "Loading the knowledge folders",
        KnowledgeWords::EmptyTitle => "No knowledge folders yet",
        KnowledgeWords::EmptyLine => {
            "A knowledge folder is a Drive folder holding one document per language, named like guide.en.md or guide.es.md."
        },
        KnowledgeWords::EmptyFolder => "This folder has no document to read yet.",
        KnowledgeWords::DeniedTitle => "No access to knowledge",
        KnowledgeWords::Denied => "Your account cannot read these Drive folders.",
        KnowledgeWords::NextDenied => "Ask whoever shares the folder for access.",
        KnowledgeWords::DocumentDenied => "You cannot read this document.",
        KnowledgeWords::Unavailable => "Knowledge unavailable",
        KnowledgeWords::NextLoad => "Check the connection, then try again.",
        KnowledgeWords::Retry => "Try again",
        KnowledgeWords::Choose => "Choose a folder to read its document.",
        KnowledgeWords::DocLoading => "Loading the document",
        KnowledgeWords::Document => "Document",
        KnowledgeWords::NotTranslated => "Not translated into {{wanted}} yet; showing {{shown}}.",
        KnowledgeWords::Languages => "Languages: {{list}}",
        KnowledgeWords::Access => "Access",
        KnowledgeWords::YourAccess => "Your access: {{level}}",
        KnowledgeWords::NoLevel => "Your access level is not stated.",
        KnowledgeWords::ReadOnly => {
            "Only someone who can share this folder can change who has access."
        },
        KnowledgeWords::ManageAccess => "Manage access in the Drive",
        KnowledgeWords::Person => "{{name}}, {{level}}",
        KnowledgeWords::Through => "{{name}}, {{level}}, through a folder above",
        KnowledgeWords::Truncated => "The document continues in the Drive.",
        KnowledgeWords::NodeLabel => "{{name}}, {{languages}}",
        KnowledgeWords::LanguageEn => "English",
        KnowledgeWords::LanguageEs => "Spanish",
        KnowledgeWords::LanguageFr => "French",
        KnowledgeWords::CmdOpen => "Open the knowledge folders",
        KnowledgeWords::CmdOpenNode => "Open the focused folder",
        KnowledgeWords::LanguageNl => "Dutch",
    }
}
