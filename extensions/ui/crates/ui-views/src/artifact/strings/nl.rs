//! The working pane's words in Dutch.

use super::ArtifactWords;

#[must_use]
pub(super) const fn text(key: ArtifactWords) -> &'static str {
    match key {
        ArtifactWords::Pane => "Werkvenster",
        ArtifactWords::Submit => "Versturen",
        ArtifactWords::Required => "Vul dit veld in.",
        ArtifactWords::NotANumber => "Voer een getal in, zoals 42 of 3,5.",
        ArtifactWords::CopyTable => "Tabel kopiëren",
        ArtifactWords::EmptyTable => "Nog geen rijen.",
        ArtifactWords::EmptyList => "Nog geen items.",
        ArtifactWords::EmptyChart => "Nog geen waarden om in een grafiek te zetten.",
        ArtifactWords::EmptyText => "Nog geen tekst.",
        ArtifactWords::Done => "klaar",
        ArtifactWords::NotDone => "niet klaar",
        ArtifactWords::Yes => "Ja",
        ArtifactWords::No => "Nee",
        ArtifactWords::KindText => "Document",
        ArtifactWords::KindTable => "Tabel",
        ArtifactWords::KindList => "Lijst",
        ArtifactWords::KindChart => "Grafiek",
        ArtifactWords::KindForm => "Formulier",
        ArtifactWords::Version => "Versie {{n}}",
        ArtifactWords::RowOne => "{{count}} rij",
        ArtifactWords::RowOther => "{{count}} rijen",
        ArtifactWords::CmdSubmit => "Het formulier versturen",
        ArtifactWords::CmdCopyTable => "De tabel kopiëren",
    }
}
