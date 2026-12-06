//! Knowledge's words in Dutch.

use super::KnowledgeWords;

#[must_use]
pub(super) const fn text(key: KnowledgeWords) -> &'static str {
    match key {
        KnowledgeWords::Knowledge => "Kennis",
        KnowledgeWords::Description => {
            "Naslagdocumenten in de Drive: één map per onderwerp, één document per taal."
        },
        KnowledgeWords::Back => "Terug naar het Brain",
        KnowledgeWords::AllFolders => "Alle mappen",
        KnowledgeWords::Tree => "Kennismappen",
        KnowledgeWords::Loading => "De kennismappen laden",
        KnowledgeWords::EmptyTitle => "Nog geen kennismappen",
        KnowledgeWords::EmptyLine => {
            "Een kennismap is een Drive-map met één document per taal, genoemd als gids.en.md of gids.nl.md."
        },
        KnowledgeWords::EmptyFolder => "Deze map heeft nog geen document om te lezen.",
        KnowledgeWords::DeniedTitle => "Geen toegang tot kennis",
        KnowledgeWords::Denied => "Je account kan deze Drive-mappen niet lezen.",
        KnowledgeWords::NextDenied => "Vraag degene die de map deelt om toegang.",
        KnowledgeWords::DocumentDenied => "Je kunt dit document niet lezen.",
        KnowledgeWords::Unavailable => "Kennis niet beschikbaar",
        KnowledgeWords::NextLoad => "Controleer de verbinding en probeer het opnieuw.",
        KnowledgeWords::Retry => "Opnieuw proberen",
        KnowledgeWords::Choose => "Kies een map om het document te lezen.",
        KnowledgeWords::DocLoading => "Het document laden",
        KnowledgeWords::Document => "Document",
        KnowledgeWords::NotTranslated => {
            "Nog niet vertaald in het {{wanted}}; getoond in het {{shown}}."
        },
        KnowledgeWords::Languages => "Talen: {{list}}",
        KnowledgeWords::Access => "Toegang",
        KnowledgeWords::YourAccess => "Jouw toegang: {{level}}",
        KnowledgeWords::NoLevel => "Je toegangsniveau is niet vermeld.",
        KnowledgeWords::ReadOnly => {
            "Alleen wie deze map kan delen, kan wijzigen wie toegang heeft."
        },
        KnowledgeWords::ManageAccess => "Toegang beheren in de Drive",
        KnowledgeWords::Person => "{{name}}, {{level}}",
        KnowledgeWords::Through => "{{name}}, {{level}}, via een bovenliggende map",
        KnowledgeWords::Truncated => "Het document gaat verder in de Drive.",
        KnowledgeWords::NodeLabel => "{{name}}, {{languages}}",
        KnowledgeWords::LanguageEn => "Engels",
        KnowledgeWords::LanguageEs => "Spaans",
        KnowledgeWords::LanguageFr => "Frans",
        KnowledgeWords::CmdOpen => "De kennismappen openen",
        KnowledgeWords::CmdOpenNode => "De geselecteerde map openen",
        KnowledgeWords::LanguageNl => "Nederlands",
    }
}
