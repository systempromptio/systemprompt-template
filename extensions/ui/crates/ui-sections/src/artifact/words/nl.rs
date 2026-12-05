//! What the Artifacts section says in Dutch.

use super::ArtifactSay;

#[must_use]
pub(super) const fn text(key: ArtifactSay) -> &'static str {
    match key {
        ArtifactSay::Expand => "Uitvouwen",
        ArtifactSay::Collapse => "Invouwen",
        ArtifactSay::OpenInPane => "Openen in het paneel",
        ArtifactSay::Copy => "Tabel kopiëren",
        ArtifactSay::Copied => "Gekopieerd",
        ArtifactSay::Filter => "Rijen filteren",
        ArtifactSay::ClearFilter => "Filter wissen",
        ArtifactSay::NoMatch => "Geen rijen komen overeen met het filter.",
        ArtifactSay::SortedAsc => "Oplopend gesorteerd",
        ArtifactSay::SortedDesc => "Aflopend gesorteerd",
        ArtifactSay::Submit => "Versturen",
        ArtifactSay::Sending => "Bezig met versturen",
        ArtifactSay::Sent => "Verstuurd",
        ArtifactSay::NotSent => "Niet verstuurd. Probeer het opnieuw.",
        ArtifactSay::Stale => {
            "Dit formulier heeft een nieuwere versie. Controleer het en verstuur het opnieuw."
        },
        ArtifactSay::Withheld => "Nog niet beschikbaar op dit apparaat.",
        ArtifactSay::Unreadable => "Het artefact kon niet worden gelezen.",
        ArtifactSay::Retry => "Opnieuw proberen",
        ArtifactSay::Required => "Verplicht",
        ArtifactSay::KindText => "Tekst",
        ArtifactSay::KindTable => "Tabel",
        ArtifactSay::KindList => "Lijst",
        ArtifactSay::KindChart => "Grafiek",
        ArtifactSay::KindForm => "Formulier",
        ArtifactSay::Version => "Versie {{n}}",
        ArtifactSay::Count => "{{n}} artefacten",
        ArtifactSay::CountOne => "1 artefact",
        ArtifactSay::ListTitle => "Artefacten in deze chat",
        ArtifactSay::Empty => "Nog geen artefacten in deze chat.",
        ArtifactSay::Loading => "Laden",
        ArtifactSay::More => "Meer",
    }
}
