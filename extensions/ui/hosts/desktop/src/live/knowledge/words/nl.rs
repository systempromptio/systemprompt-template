//! The Brain host side's words in Dutch.

use super::KnowledgeHostWords;

#[must_use]
pub(super) const fn text(key: KnowledgeHostWords) -> &'static str {
    match key {
        KnowledgeHostWords::Title => "Kennis",
        KnowledgeHostWords::Console => "Console",
        KnowledgeHostWords::Downloading => "{{name}} downloaden: {{percent}}%",
        KnowledgeHostWords::DownloadingBytes => "{{name}} downloaden: {{received}} bytes",
        KnowledgeHostWords::CancelDownload => "Download annuleren",
        KnowledgeHostWords::Unwritable => {
            "Het bestand kon niet op deze computer worden geschreven."
        },
        KnowledgeHostWords::NotCreatedSpace => "De ruimte is niet gemaakt",
        KnowledgeHostWords::Access => "Toegang",
        KnowledgeHostWords::CloseAccess => "Toegang sluiten",
        KnowledgeHostWords::AddFile => "Een bestand toevoegen",
        KnowledgeHostWords::Untitled => "Zonder titel",
        KnowledgeHostWords::NewFolder => "Nieuwe map",
        KnowledgeHostWords::NotChanged => "De kennisbank is niet gewijzigd",
        KnowledgeHostWords::NotCreated => "Het document is niet aangemaakt",
        KnowledgeHostWords::NotUploaded => "Het bestand is niet toegevoegd",
        KnowledgeHostWords::NotDownloaded => "Het bestand is niet gedownload",
        KnowledgeHostWords::LastCopy => "de laatst gelezen kopie",
        KnowledgeHostWords::SignedOut => {
            "Er is geen instantie aangemeld. Meld je aan en probeer het opnieuw."
        },
        KnowledgeHostWords::Offline => {
            "De instantie is niet bereikbaar. Controleer de verbinding en probeer het opnieuw."
        },
        KnowledgeHostWords::Denied => {
            "Je hebt hier geen toegang toe. Vraag het een beheerder van de ruimte."
        },
        KnowledgeHostWords::NotFound => {
            "Dit document bestaat niet meer. De boom is opnieuw gelezen."
        },
        KnowledgeHostWords::Conflict => "Iemand heeft eerder een nieuwere versie opgeslagen.",
        KnowledgeHostWords::Invalid => {
            "De instantie weigerde de invoer. Controleer de velden en probeer het opnieuw."
        },
        KnowledgeHostWords::InvalidMove => "Een document kan daar niet naartoe.",
        KnowledgeHostWords::AssetRefused => "De instantie weigerde dit bestand.",
        KnowledgeHostWords::TooLarge => "Het bestand is te groot voor de instantie.",
        KnowledgeHostWords::SearchUnavailable => "Zoeken is nu niet beschikbaar op de instantie.",
        KnowledgeHostWords::AnswerUnavailable => {
            "Antwoorden zijn nu niet beschikbaar op de instantie."
        },
        KnowledgeHostWords::Unreadable => "Het bestand kon op deze computer niet worden gelezen.",
        KnowledgeHostWords::Failed => {
            "De instantie gaf een onverwacht antwoord. Probeer het zo opnieuw."
        },
    }
}
