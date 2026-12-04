//! The knowledge pages' words in Dutch.

use super::PhoneKnowledgeWords;

#[must_use]
pub(super) const fn text(key: PhoneKnowledgeWords) -> &'static str {
    match key {
        PhoneKnowledgeWords::Title => "Kennisbank",
        PhoneKnowledgeWords::Spaces => "Ruimtes",
        PhoneKnowledgeWords::Loading => "Kennisbank laden",
        PhoneKnowledgeWords::NoSpaces => "Geen ruimtes die je kunt lezen.",
        PhoneKnowledgeWords::Empty => "Hier staan geen documenten.",
        PhoneKnowledgeWords::Failed => "De kennisbank kon niet worden gelezen.",
        PhoneKnowledgeWords::NotHere => "Hier niet beschikbaar",
        PhoneKnowledgeWords::Retry => "Opnieuw",
        PhoneKnowledgeWords::Up => "Terug naar {{place}}",
        PhoneKnowledgeWords::SpaceKind => "Ruimte",
        PhoneKnowledgeWords::DocumentKind => "Document",
        PhoneKnowledgeWords::HasPages => "Document met pagina's",
        PhoneKnowledgeWords::ReadThis => "{{title}} lezen",
        PhoneKnowledgeWords::Search => "Zoeken of vragen",
        PhoneKnowledgeWords::Searching => "Zoeken",
        PhoneKnowledgeWords::SearchFailed => "Het zoeken is mislukt.",
        PhoneKnowledgeWords::NoHits => "Niets komt overeen met {{query}}.",
        PhoneKnowledgeWords::TextOnly => "Alleen op tekst gezocht.",
        PhoneKnowledgeWords::Results => "Resultaten",
        PhoneKnowledgeWords::Answer => "Antwoord",
        PhoneKnowledgeWords::Asking => "Antwoord zoeken",
        PhoneKnowledgeWords::NotFound => "Geen antwoord in de documenten die je kunt lezen.",
        PhoneKnowledgeWords::AnswerFailed => "Er kon geen antwoord worden gegeven.",
        PhoneKnowledgeWords::Source => "Bron {{number}}: {{title}}",
        PhoneKnowledgeWords::Opening => "Document openen",
        PhoneKnowledgeWords::OpenFailed => "Het document kon niet worden geopend.",
        PhoneKnowledgeWords::BodyEmpty => "Dit document is leeg.",
        PhoneKnowledgeWords::Language => "Taal",
        PhoneKnowledgeWords::NewPage => "Nieuwe pagina",
        PhoneKnowledgeWords::PageTitle => "Titel",
        PhoneKnowledgeWords::NeedTitle => "Geef de pagina een titel.",
        PhoneKnowledgeWords::Create => "Pagina toevoegen",
        PhoneKnowledgeWords::EditPage => "Bewerken",
        PhoneKnowledgeWords::Body => "Tekst (Markdown)",
        PhoneKnowledgeWords::Save => "Opslaan",
        PhoneKnowledgeWords::Bin => "Naar prullenbak",
        PhoneKnowledgeWords::BinAsk => "Deze pagina naar de prullenbak verplaatsen?",
        PhoneKnowledgeWords::BinBody => {
            "Ze verlaat de kennisbank met de pagina's eronder. Wie de ruimte beheert, kan haar terugzetten."
        },
        PhoneKnowledgeWords::Cancel => "Annuleren",
        PhoneKnowledgeWords::Actions => "Pagina-acties",
    }
}
