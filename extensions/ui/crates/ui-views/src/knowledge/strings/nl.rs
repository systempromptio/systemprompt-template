//! The knowledge base's words in Dutch.

use super::KnowledgeWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: KnowledgeWords) -> &'static str {
    match key {
        KnowledgeWords::Title => "Brain",
        KnowledgeWords::Description => {
            "Documentatie uit Odoo Knowledge, in de ruimtes die je Odoo-gebruiker kan openen."
        },
        KnowledgeWords::Search => "Zoeken in kennis",
        KnowledgeWords::SearchHint => {
            "Stel een volledige vraag, bijvoorbeeld \"hoelang worden back-ups bewaard\"."
        },
        KnowledgeWords::SearchEmpty => {
            "Geen documenten gevonden. Probeer een vraag, bijvoorbeeld \"hoelang worden back-ups bewaard\"."
        },
        KnowledgeWords::SearchResults => "Zoekresultaten",
        KnowledgeWords::Tree => "Documenten",
        KnowledgeWords::FooterTitle => "Odoo Knowledge",
        KnowledgeWords::FooterText => "Als {{user}}. Je ziet wat je Odoo-gebruiker kan zien.",
        KnowledgeWords::Access => "Toegang",
        KnowledgeWords::Edit => "Bewerken",
        KnowledgeWords::EditLocked => "Bewerk het in de Git-bron",
        KnowledgeWords::EditNoRights => "Je kunt dit document lezen, niet bewerken",
        KnowledgeWords::Save => "Opslaan",
        KnowledgeWords::Cancel => "Annuleren",
        KnowledgeWords::Source => "Markdown-bron",
        KnowledgeWords::Editor => "Markdown bewerken",
        KnowledgeWords::Mode => "Documentweergave",
        KnowledgeWords::ModeView => "Weergave",
        KnowledgeWords::ModeMarkdown => "Markdown",
        KnowledgeWords::Language => "Taal",
        KnowledgeWords::OriginManaged => "Git",
        KnowledgeWords::OriginMirror => "Git, alleen-lezen",
        KnowledgeWords::OriginNative => "Native",
        KnowledgeWords::MetaType => "Type",
        KnowledgeWords::MetaOwner => "Eigenaar",
        KnowledgeWords::MetaCanon => "Canonieke status",
        KnowledgeWords::MetaUpdated => "Bijgewerkt",
        KnowledgeWords::CanonVerified => "Geverifieerd tot {{date}}",
        KnowledgeWords::CanonDraft => "Concept, nog door niemand ondertekend",
        KnowledgeWords::CanonSource => "Onderhouden door de bron",
        KnowledgeWords::NoticeSaved => "Opgeslagen in Odoo.",
        KnowledgeWords::NoticeSavedText => {
            "De laatste wijziging komt in {{repo}} terecht bij de volgende geplande publicatie. Je hoeft niets te doen."
        },
        KnowledgeWords::NoticeMirror => "Gespiegeld uit Git, alleen-lezen.",
        KnowledgeWords::NoticeMirrorText => {
            "Bewerk het in de bron: {{repo}}. Odoo neemt de wijziging over bij de volgende synchronisatie."
        },
        KnowledgeWords::AccessLede => {
            "Odoo Knowledge bepaalt wie dit document kan openen en wijzigen. Jij: {{role}}."
        },
        KnowledgeWords::AccessMirror => {
            "Alleen-lezen voor iedereen in Odoo, omdat het document uit Git gespiegeld wordt. Schrijftoegang wordt in de repository beheerd."
        },
        KnowledgeWords::AccessInherited => "Geërfd",
        KnowledgeWords::AccessExplicit => "Expliciet",
        KnowledgeWords::AccessFromSpace => "Van {{space}}",
        KnowledgeWords::AccessFromDoc => "Ingesteld op dit document",
        KnowledgeWords::AccessRole => "Toegang voor {{group}}",
        KnowledgeWords::AccessShare => "Delen met een groep",
        KnowledgeWords::RoleRead => "Kan lezen",
        KnowledgeWords::RoleEdit => "Kan bewerken",
        KnowledgeWords::Loading => "De brain wordt geladen",
        KnowledgeWords::OfflineTitle => "Je bent offline",
        KnowledgeWords::Offline => "De brain is nu niet bereikbaar.",
        KnowledgeWords::NextOffline => {
            "Wat al geladen is blijft zichtbaar; wijzigingen wachten op de verbinding."
        },
        KnowledgeWords::DeniedTitle => "Geen toegang",
        KnowledgeWords::Denied => "Je account mag de brain niet openen.",
        KnowledgeWords::DeniedRule => "Je account mag de brain niet openen ({{rule}}).",
        KnowledgeWords::NextDenied => "Vraag een beheerder om toegang.",
        KnowledgeWords::FailedTitle => "De brain is niet geladen",
        KnowledgeWords::NextFailed => "Probeer het zo opnieuw.",
        KnowledgeWords::Retry => "Opnieuw proberen",
        KnowledgeWords::Spaces => "Ruimtes",
        KnowledgeWords::TreeEmpty => "Nog geen ruimtes.",
        KnowledgeWords::TreeEmptyLine => {
            "Hier verschijnen de ruimtes die met je gedeeld zijn, elk met zijn documenten."
        },
        KnowledgeWords::SpaceEmpty => "Deze ruimte heeft nog geen documenten.",
        KnowledgeWords::ChildrenLoading => "De documenten worden geladen",
        KnowledgeWords::ChildrenFailed => "Deze documenten zijn niet geladen.",
        KnowledgeWords::Folder => "Map",
        KnowledgeWords::Document => "Document",
        KnowledgeWords::OpenNow => "Nu geopend",
        KnowledgeWords::ReadOnly => "Alleen-lezen",
        KnowledgeWords::NewDocument => "Nieuw document",
        KnowledgeWords::NewFolder => "Nieuwe map",
        KnowledgeWords::NewIn => "Nieuw in {{name}}",
        KnowledgeWords::Rename => "Naam wijzigen",
        KnowledgeWords::RenameField => "Nieuwe naam voor {{name}}",
        KnowledgeWords::Trash => "Naar de prullenbak",
        KnowledgeWords::Restore => "Terugzetten",
        KnowledgeWords::TrashTitle => "Prullenbak",
        KnowledgeWords::ShowTrash => "Prullenbak tonen",
        KnowledgeWords::HideTrash => "Prullenbak verbergen",
        KnowledgeWords::TrashEmpty => "De prullenbak is leeg.",
        KnowledgeWords::TrashedFrom => "Stond in {{space}}",
        KnowledgeWords::MoveList => "Documenten van {{space}}, sleep er een om het te verplaatsen",
        KnowledgeWords::Expand => "{{name}} uitvouwen",
        KnowledgeWords::Collapse => "{{name}} samenvouwen",
        KnowledgeWords::CmdOpen => "Het document openen",
        KnowledgeWords::CmdFocus => "Naar het document in de boom",
        KnowledgeWords::CmdExpand => "De map uitvouwen",
        KnowledgeWords::CmdCollapse => "De map samenvouwen",
        KnowledgeWords::CmdNextRow => "Volgend document in de boom",
        KnowledgeWords::CmdPreviousRow => "Vorig document in de boom",
        KnowledgeWords::CmdFirstRow => "Eerste document in de boom",
        KnowledgeWords::CmdLastRow => "Laatste document in de boom",
        KnowledgeWords::CmdNewDocument => "Nieuw document in de brain",
        KnowledgeWords::CmdNewFolder => "Nieuwe map in de brain",
        KnowledgeWords::CmdRename => "De naam van het document wijzigen",
        KnowledgeWords::CmdSaveRename => "De nieuwe naam opslaan",
        KnowledgeWords::CmdCancelRename => "De oude naam behouden",
        KnowledgeWords::CmdTrash => "Het document naar de prullenbak",
        KnowledgeWords::CmdRestore => "Het document terugzetten",
        KnowledgeWords::CmdToggleTrash => "De prullenbak van de brain tonen of verbergen",
        KnowledgeWords::CmdRetryTree => "De brain opnieuw laden",
        KnowledgeWords::CmdRetryChildren => "De map opnieuw laden",
        KnowledgeWords::Ask => "Vragen",
        KnowledgeWords::Clear => "Zoekopdracht wissen",
        KnowledgeWords::Searching => "Bezig met zoeken in de brain",
        KnowledgeWords::ResultCount => "{{count}} resultaten",
        KnowledgeWords::ResultIn => "{{title}}, in {{space}}",
        KnowledgeWords::TextOnly => {
            "Alleen op woorden gezocht: zoeken op betekenis is nu niet beschikbaar."
        },
        KnowledgeWords::Filters => "Filters",
        KnowledgeWords::ShowFilters => "Filters tonen",
        KnowledgeWords::HideFilters => "Filters verbergen",
        KnowledgeWords::AllSpaces => "Alle ruimtes",
        KnowledgeWords::AnyLanguage => "Elke taal",
        KnowledgeWords::AnswerTitle => "Antwoord",
        KnowledgeWords::Asking => "Het antwoord wordt geschreven",
        KnowledgeWords::Sources => "Bronnen",
        KnowledgeWords::Citation => "[{{number}}] {{title}}",
        KnowledgeWords::NotFoundTitle => "Geen antwoord in de brain",
        KnowledgeWords::NotFound => {
            "Geen document in de brain beantwoordt dit. Probeer andere woorden of verruim de filters."
        },
        KnowledgeWords::AnswerFailed => "Het antwoord kon niet worden geschreven.",
        KnowledgeWords::CmdAsk => "De brain vragen",
        KnowledgeWords::CmdClear => "De zoekopdracht in de brain wissen",
        KnowledgeWords::CmdOpenResult => "Het resultaat openen",
        KnowledgeWords::CmdNextResult => "Volgend resultaat",
        KnowledgeWords::CmdPreviousResult => "Vorig resultaat",
        KnowledgeWords::CmdToggleFilters => "Zoekfilters tonen of verbergen",
        KnowledgeWords::CmdToggleSpace => "Wel of niet in een ruimte zoeken",
        KnowledgeWords::CmdPickLanguage => "In een taal zoeken",
        KnowledgeWords::CmdAnyLanguage => "In elke taal zoeken",
        KnowledgeWords::CmdRetrySearch => "Opnieuw zoeken",
        KnowledgeWords::PageTitle => "Kennis",
        KnowledgeWords::PageDescription => {
            "De documenten van je team in ruimtes: zoek en bevraag ze, lees en bewerk ze, en kies wie elk document ziet."
        },
    }
}
