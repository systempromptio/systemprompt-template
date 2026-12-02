//! The composer's words in Dutch.

use super::ComposerWords;

#[must_use]
pub(super) const fn text(key: ComposerWords) -> &'static str {
    match key {
        ComposerWords::Composer => "Berichtvenster",
        ComposerWords::Message => "Bericht",
        ComposerWords::Placeholder => "Vraag om een wijziging, een review of een antwoord",
        ComposerWords::PlaceholderStreaming => "Vul de aanvraag aan terwijl die loopt",
        ComposerWords::Send => "Versturen",
        ComposerWords::Sending => "Bezig met versturen",
        ComposerWords::Stop => "Stoppen",
        ComposerWords::Stopping => "Bezig met stoppen",
        ComposerWords::Stopped => {
            "Je hebt dit antwoord gestopt. Stuur een bericht om verder te gaan."
        },
        ComposerWords::NotDone => "Dat had geen effect: {{cause}}",
        ComposerWords::Attach => "Bestanden bijvoegen",
        ComposerWords::Attachments => "Bijlagen",
        ComposerWords::NoModel => "Kies een model",
        ComposerWords::Model => "Model: {{name}}, ander model kiezen",
        ComposerWords::Greeting => "Waar gaan we aan werken?",
        ComposerWords::Suggestions => "Suggesties",
        ComposerWords::Dictate => "Dicteren",
        ComposerWords::StopDictation => "Stoppen met dicteren",
        ComposerWords::Listening => "Luistert",
        ComposerWords::Heard => "Gehoord: {{words}}",
        ComposerWords::UploadOpening => "Lezen",
        ComposerWords::Uploading => "{{sent}} van {{total}} KB",
        ComposerWords::Uploaded => "Klaar",
        ComposerWords::Remove => "{{name}} verwijderen",
        ComposerWords::KindImage => "Afbeelding",
        ComposerWords::KindPdf => "PDF",
        ComposerWords::KindFile => "Bestand",
        ComposerWords::Bytes => "{{count}} bytes",
        ComposerWords::NoGit => "Geen Git",
        ComposerWords::NoGitLabel => "Geen git-repository",
        ComposerWords::Context => "Sessiecontext",
        ComposerWords::Project => "Project: {{name}}, ander project kiezen",
        ComposerWords::Branch => "Branch: {{name}}",
        ComposerWords::Agent => "Agent: {{name}}",
        ComposerWords::TokensShort => "{{amount}}k tokens",
        ComposerWords::TokensFew => "{{count}} tokens",
        ComposerWords::TokensLabel => "Tokens gebruikt in deze sessie: {{tokens}}",
        ComposerWords::PaletteModel => "Ander model kiezen",
        ComposerWords::PaletteSuggestion => "De geselecteerde suggestie gebruiken",
        ComposerWords::PaletteDictate => "Dicteren starten of stoppen",
        ComposerWords::PaletteCommands => "Een opdracht uitvoeren",
        ComposerWords::PaletteMentions => "Een bestand vermelden",
        ComposerWords::PaletteCommand => "De geselecteerde opdracht uitvoeren",
        ComposerWords::PaletteMention => "Het geselecteerde bestand vermelden",
        ComposerWords::PalettePaste => "De gekopieerde afbeelding bijvoegen",
    }
}
