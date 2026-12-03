//! The knowledge document page: the words in Dutch.

use super::DocumentWords;

#[must_use]
pub(super) const fn text(key: DocumentWords) -> &'static str {
    match key {
        DocumentWords::Page => "Document",
        DocumentWords::Crumbs => "Waar dit document staat",
        DocumentWords::Properties => "Eigenschappen",
        DocumentWords::ShowProperties => "De eigenschappen tonen",
        DocumentWords::HideProperties => "De eigenschappen verbergen",
        DocumentWords::NoProperties => "Deze ruimte declareert geen eigenschappen.",
        DocumentWords::Property => "{{name}}: {{value}}",
        DocumentWords::Yes => "Ja",
        DocumentWords::No => "Nee",
        DocumentWords::NotSet => "Niet ingevuld",
        DocumentWords::Revision => "Revisie {{number}}, bewerkt door {{who}} {{ago}}",
        DocumentWords::RevisionAnon => "Revisie {{number}}, bewerkt {{ago}}",
        DocumentWords::Files => "Bestanden",
        DocumentWords::File => "{{name}}, {{size}} KB",
        DocumentWords::Image => "Afbeelding {{name}}, {{size}} KB",
        DocumentWords::EmptyBody => "Dit document heeft nog geen tekst.",
        DocumentWords::Loading => "Het document wordt geladen",
        DocumentWords::Offline => "Je bent offline. Dit is de kopie van je laatste bezoek.",
        DocumentWords::Refused => "Je kunt dit document niet openen",
        DocumentWords::Failed => "Het document is niet geladen",
        DocumentWords::Retry => "Opnieuw proberen",
        DocumentWords::NoDocumentTitle => "Geen document geopend",
        DocumentWords::NoDocument => "Kies een document in de boom.",
        DocumentWords::Title => "Titel",
        DocumentWords::Editor => "Markdown bewerken",
        DocumentWords::Body => "Tekst van het document",
        DocumentWords::Source => "Markdown-bron",
        DocumentWords::Save => "Opslaan",
        DocumentWords::Cancel => "Annuleren",
        DocumentWords::Clean => "Geen wijzigingen",
        DocumentWords::Dirty => "Niet-opgeslagen wijzigingen",
        DocumentWords::Saving => "Opslaan…",
        DocumentWords::Saved => "Opgeslagen",
        DocumentWords::SaveFailed => "Het opslaan is niet gelukt",
        DocumentWords::SaveOffline => {
            "Opslaan vraagt een verbinding. Je wijzigingen blijven hier tot je weer online bent."
        },
        DocumentWords::ConflictTitle => "Iemand heeft een nieuwere versie opgeslagen",
        DocumentWords::Conflict => {
            "{{who}} heeft revisie {{number}} {{ago}} opgeslagen, terwijl jij aan het bewerken was."
        },
        DocumentWords::ConflictNext => {
            "Houd de jouwe om eroverheen op te slaan, of laad de hunne en verlies je wijzigingen."
        },
        DocumentWords::Someone => "Iemand",
        DocumentWords::KeepMine => "Mijn versie houden",
        DocumentWords::TakeTheirs => "Hun versie laden",
        DocumentWords::DiscardTitle => "Je wijzigingen weggooien?",
        DocumentWords::DiscardText => "Je wijzigingen aan dit document gaan verloren.",
        DocumentWords::Discard => "Weggooien",
        DocumentWords::KeepEditing => "Verder bewerken",
        DocumentWords::CmdCrumb => "Naar een bovenliggende map",
        DocumentWords::CmdProperties => "De eigenschappen tonen of verbergen",
        DocumentWords::CmdFlag => "Een ja-of-nee-eigenschap omzetten",
        DocumentWords::CmdOpenChoice => "Een waarde voor een eigenschap kiezen",
        DocumentWords::CmdCloseChoice => "De keuzes van de eigenschap sluiten",
        DocumentWords::CmdChoose => "De waarde van de eigenschap instellen",
        DocumentWords::CmdTag => "Een label toevoegen of verwijderen",
        DocumentWords::CmdFile => "Een bestand van het document openen",
        DocumentWords::CmdSave => "Het document opslaan",
        DocumentWords::CmdDiscard => "De bewerking annuleren",
        DocumentWords::CmdConfirmDiscard => "De wijzigingen weggooien",
        DocumentWords::CmdKeepEditing => "Terug naar bewerken",
        DocumentWords::CmdKeepMine => "Mijn versie houden en opslaan",
        DocumentWords::CmdTakeTheirs => "De nieuwere versie laden",
        DocumentWords::CmdRetry => "Het document opnieuw laden",
    }
}
