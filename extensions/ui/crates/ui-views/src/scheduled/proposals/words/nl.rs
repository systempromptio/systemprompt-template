//! A routine proposal card's words in Dutch.

use super::ProposalWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: ProposalWords) -> &'static str {
    match key {
        ProposalWords::CreateTitle => "De agent wil een taak maken",
        ProposalWords::CreateNote => "Er wordt niets gemaakt tot je op Plannen drukt.",
        ProposalWords::UpdateTitle => "De agent wil een taak wijzigen",
        ProposalWords::UpdateNote => "Er verandert niets tot je op Opslaan drukt.",
        ProposalWords::DeleteTitle => "De agent wil een taak verwijderen",
        ProposalWords::DeleteNote => "Het schema stopt. Runs die al gebeurd zijn blijven bestaan.",
        ProposalWords::RunTitle => "Nu uitvoeren?",
        ProposalWords::RunNote => {
            "Deze taak staat op Niet vragen: ze kan bestanden wijzigen en opdrachten uitvoeren zonder het te vragen. Er draait niets tot je op Nu uitvoeren drukt."
        },
        ProposalWords::SettingsTitle => "De agent wil een instelling wijzigen",
        ProposalWords::Schedule => "Plannen",
        ProposalWords::Save => "Opslaan",
        ProposalWords::Delete => "Verwijderen",
        ProposalWords::RunNow => "Nu uitvoeren",
        ProposalWords::Edit => "Eerst bewerken",
        ProposalWords::DoneEditing => "Stoppen met bewerken",
        ProposalWords::RejectReason => "Weigeren met een reden",
        ProposalWords::Reject => "Weigeren",
        ProposalWords::Cancel => "Annuleren",
        ProposalWords::Reason => "Waarom niet",
        ProposalWords::ReasonHint => "Zeg de agent wat er anders moet",
        ProposalWords::Name => "Naam",
        ProposalWords::Instructions => "Instructies",
        ProposalWords::NewInstructions => "Nieuwe instructies",
        ProposalWords::Changes => "Wat er verandert",
        ProposalWords::Fields => "De taak",
        ProposalWords::ChangeLine => "{{field}}: van {{before}} naar {{after}}",
        ProposalWords::FieldLine => "{{field}}: {{value}}",
        ProposalWords::None => "Geen",
        ProposalWords::On => "Aan",
        ProposalWords::Off => "Uit",
        ProposalWords::FieldRoutine => "Taak",
        ProposalWords::FieldSchedule => "Schema",
        ProposalWords::FieldPlace => "Draait op",
        ProposalWords::FieldPermissions => "Rechten",
        ProposalWords::FieldFolder => "Projectmap",
        ProposalWords::FieldConnectors => "Connectoren",
        ProposalWords::FieldNotify => "Meldingen",
        ProposalWords::FieldRuns => "Voert uit",
        ProposalWords::FieldCheck => "Alleen als",
        ProposalWords::FieldRetry => "Als het mislukt",
        ProposalWords::FieldBackground => "Taken laten doorlopen met de app gesloten",
        ProposalWords::FieldOrigin => "Herkomst",
        ProposalWords::WarnBypass => {
            "De taak kan bestanden wijzigen en opdrachten uitvoeren zonder het te vragen."
        },
        ProposalWords::WarnCommand => {
            "Elke run voert deze opdracht als jou uit op je computer, zonder te vragen."
        },
        ProposalWords::WarnAsks => {
            "Elke run wacht op je antwoord als hij toestemming nodig heeft voor een tool."
        },
        ProposalWords::Missing => {
            "Nog niet bij je inloggegevens: {{names}}. Maak ze daar eerst aan; de agent vraagt nooit om hun waarden in de chat."
        },
        ProposalWords::Credentials => "Inloggegevens",
        ProposalWords::ShowInput => "Volledige invoer tonen",
        ProposalWords::HideInput => "Volledige invoer verbergen",
        ProposalWords::Failed => "Niet gedaan: {{cause}}",
        ProposalWords::Accepted => "Geaccepteerd",
        ProposalWords::Rejected => "Geweigerd",
        ProposalWords::RejectedWhy => "Geweigerd: {{reason}}",
        ProposalWords::CmdAccept => "Het voorstel accepteren",
        ProposalWords::CmdEdit => "Het voorstel eerst bewerken",
        ProposalWords::CmdCancelEdit => "Stoppen met het voorstel bewerken",
        ProposalWords::CmdOpenReject => "Het voorstel weigeren met een reden",
        ProposalWords::CmdCancelReject => "Het voorstel houden",
        ProposalWords::CmdReject => "Het voorstel weigeren",
        ProposalWords::CmdToggleInput => "De volledige invoer tonen of verbergen",
        ProposalWords::CmdCredentials => "De inloggegevens openen",
        ProposalWords::CreateWithChat => "Maken met een chat",
        ProposalWords::CmdCreateWithChat => "Een geplande taak maken in een chat",
        ProposalWords::SetupPrompt => {
            "Help me een geplande taak in te stellen. Vraag me wat ze moet doen, hoe vaak en wanneer ze moet draaien, en maak ze daarna aan."
        },
        ProposalWords::FieldEvent => "Volgt",
        ProposalWords::FieldCommand => "Opdracht",
        ProposalWords::WithheldLine => {
            "{{field}}: {{value}}. Deze computer voert dit nog niet uit."
        },
        ProposalWords::CloudWaiting => {
            "Wachten op toegang tot Cloud. Deze kaart kan worden beantwoord zodra Cloud klaar is."
        },
        ProposalWords::CloudUnavailable => {
            "Cloud is niet beschikbaar voor dit account, dus de taak is daar niet gemaakt. De agent is op de hoogte gebracht."
        },
        ProposalWords::RetryValue => "Nog {{attempts}} pogingen, met {{minutes}} minuten ertussen",
    }
}
