//! What the knowledge section says in Dutch.

use super::KnowledgeSay;

#[must_use]
pub(super) const fn text(key: KnowledgeSay) -> &'static str {
    match key {
        KnowledgeSay::WithheldHere => "Deze telefoon biedt {{what}} nog niet.",
        KnowledgeSay::CanRead => "het lezen van de kennisbank",
        KnowledgeSay::CanChange => "het wijzigen van de kennisbank",
        KnowledgeSay::SignIn => "Meld je opnieuw aan om de kennisbank te lezen.",
        KnowledgeSay::Forbidden => "Dit account mag dat niet doen op de instantie.",
        KnowledgeSay::NotFound => "De instantie heeft het niet.",
        KnowledgeSay::Conflict => {
            "De pagina is gewijzigd voordat je opslag aankwam. Open haar opnieuw en herhaal de wijziging."
        },
        KnowledgeSay::Taken => "Er is al een pagina met die naam.",
        KnowledgeSay::Invalid => "De instantie weigerde wat is verzonden.",
        KnowledgeSay::SearchOff => "Zoeken is niet ingesteld op deze instantie.",
        KnowledgeSay::Unreachable => "De instantie is niet bereikbaar.",
        KnowledgeSay::Unexpected => "Het antwoord van de instantie kon niet worden gelezen.",
        KnowledgeSay::DidCreate => "Pagina toegevoegd.",
        KnowledgeSay::DidSave => "Pagina opgeslagen.",
        KnowledgeSay::DidBin => "Pagina naar de prullenbak verplaatst.",
    }
}
