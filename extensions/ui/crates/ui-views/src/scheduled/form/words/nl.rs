//! The routine form's words in Dutch.

use super::RoutineFormWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: RoutineFormWords) -> &'static str {
    match key {
        RoutineFormWords::TitleCreate => "Nieuwe routine",
        RoutineFormWords::TitleEdit => "Routine bewerken",
        RoutineFormWords::Description => {
            "Hetzelfde formulier waar een routine ook draait: alleen de plek verandert."
        },
        RoutineFormWords::Name => "Naam",
        RoutineFormWords::NamePlaceholder => "Wekelijks ticketoverzicht",
        RoutineFormWords::Prompt => "Instructies",
        RoutineFormWords::PromptPlaceholder => {
            "Vertel de agent wat hij moet doen en wat hij niet mag aanraken."
        },
        RoutineFormWords::Agent => "Agent",
        RoutineFormWords::AgentDefault => "Standaardagent",
        RoutineFormWords::Model => "Model",
        RoutineFormWords::ModelDefault => "Standaardmodel",
        RoutineFormWords::When => "Wanneer hij draait",
        RoutineFormWords::TriggerManual => "Alleen als ik hem start",
        RoutineFormWords::TriggerDaily => "Elke dag",
        RoutineFormWords::TriggerWeekdays => "Werkdagen",
        RoutineFormWords::TriggerWeekly => "Wekelijks",
        RoutineFormWords::TriggerMonthly => "Maandelijks",
        RoutineFormWords::TriggerInterval => "Om de paar minuten of uren",
        RoutineFormWords::TriggerCron => "Eigen cron",
        RoutineFormWords::TriggerOnce => "Eenmalig",
        RoutineFormWords::Time => "Tijd",
        RoutineFormWords::TimeHint => "24-uursklok, zoals 09:07.",
        RoutineFormWords::Days => "Dagen",
        RoutineFormWords::Sunday => "Zondag",
        RoutineFormWords::Monday => "Maandag",
        RoutineFormWords::Tuesday => "Dinsdag",
        RoutineFormWords::Wednesday => "Woensdag",
        RoutineFormWords::Thursday => "Donderdag",
        RoutineFormWords::Friday => "Vrijdag",
        RoutineFormWords::Saturday => "Zaterdag",
        RoutineFormWords::Day => "Dag van de maand",
        RoutineFormWords::Every => "Elke",
        RoutineFormWords::Minutes => "Minuten",
        RoutineFormWords::Hours => "Uren",
        RoutineFormWords::Cron => "Cron",
        RoutineFormWords::CronHint => "Vijf velden: minuut, uur, dag, maand, weekdag.",
        RoutineFormWords::CronEquivalent => "Cron: {{cron}}",
        RoutineFormWords::Zone => "Tijdzone",
        RoutineFormWords::OnceAt => "Draait op",
        RoutineFormWords::Next => "Volgende runs",
        RoutineFormWords::NextNone => "Nog niets te tonen.",
        RoutineFormWords::NextAt => "{{date}} om {{time}}",
        RoutineFormWords::Late => {
            "Runs op het hele uur kunnen iets later starten als veel schema's tegelijk afgaan."
        },
        RoutineFormWords::Where => "Waar hij draait",
        RoutineFormWords::Local => "Deze computer",
        RoutineFormWords::LocalText => {
            "Met je mappen, vaardigheden en connectoren. Alleen zolang de app open is."
        },
        RoutineFormWords::Cloud => "Cloud",
        RoutineFormWords::CloudText => "Draait in de cloud, ook als deze computer uit staat.",
        RoutineFormWords::CloudChecking => "Controleren of de cloud hem kan draaien.",
        RoutineFormWords::CloudUnavailable => "De cloud kan hem niet draaien: {{reason}}",
        RoutineFormWords::Inputs => "Invoer",
        RoutineFormWords::Outputs => "Uitvoer",
        RoutineFormWords::Credentials => "Inloggegevens",
        RoutineFormWords::CredentialsEmpty => {
            "Je hebt nog geen inloggegevens. Voeg er een toe bij Inloggegevens."
        },
        RoutineFormWords::CredentialExpired => "Verlopen",
        RoutineFormWords::CredentialMissing => "Ontbreekt",
        RoutineFormWords::ManageCredentials => "Inloggegevens beheren",
        RoutineFormWords::Active => "Actief",
        RoutineFormWords::ActiveHint => {
            "Zet hem uit om de routine op te slaan zonder hem te draaien."
        },
        RoutineFormWords::Attention => "Sommige velden vragen aandacht.",
        RoutineFormWords::Cancel => "Annuleren",
        RoutineFormWords::Back => "Gepland",
        RoutineFormWords::Save => "Routine opslaan",
        RoutineFormWords::Saving => "Opslaan bezig",
        RoutineFormWords::Dirty => "Niet-opgeslagen wijzigingen",
        RoutineFormWords::DiscardTitle => "Wijzigingen verwerpen?",
        RoutineFormWords::DiscardText => "Wat je in deze routine hebt gewijzigd gaat verloren.",
        RoutineFormWords::DiscardConfirm => "Verwerpen",
        RoutineFormWords::DiscardKeep => "Verder bewerken",
        RoutineFormWords::Loading => "Agents, modellen en inloggegevens worden gelezen.",
        RoutineFormWords::Offline => {
            "Je bent offline. Je wijzigingen blijven hier tot je terug bent."
        },
        RoutineFormWords::Refused => "Niet toegestaan: {{reason}}",
        RoutineFormWords::Failed => "Het formulier kon niet worden gelezen: {{cause}}",
        RoutineFormWords::Retry => "Opnieuw proberen",
        RoutineFormWords::SaveFailed => "Niet opgeslagen: {{cause}}",
        RoutineFormWords::ErrName => "Een naam is verplicht.",
        RoutineFormWords::ErrPrompt => "Schrijf de instructies.",
        RoutineFormWords::ErrAgent => "Een agent is verplicht.",
        RoutineFormWords::ErrTime => "Kies een tijd.",
        RoutineFormWords::ErrDays => "Kies minstens één dag.",
        RoutineFormWords::ErrDay => "Kies een dag van 1 tot 31.",
        RoutineFormWords::ErrCronEmpty => "Schrijf een cron: vijf velden, minuut eerst.",
        RoutineFormWords::ErrCronCount => {
            "Een cron heeft vijf velden: minuut, uur, dag, maand, weekdag."
        },
        RoutineFormWords::ErrCronMinute => "De minuut moet tussen 0 en 59 liggen.",
        RoutineFormWords::ErrCronHour => "Het uur moet tussen 0 en 23 liggen.",
        RoutineFormWords::ErrCronDay => "De dag van de maand moet tussen 1 en 31 liggen.",
        RoutineFormWords::ErrCronMonth => "De maand moet tussen 1 en 12 liggen.",
        RoutineFormWords::ErrCronWeekday => "De dag van de week moet tussen 0 en 7 liggen.",
        RoutineFormWords::ErrCronNever => "Dit schema draait nooit.",
        RoutineFormWords::ErrInterval => "Elke 1 tot 59 minuten, of 1 tot 23 uur.",
        RoutineFormWords::ErrZone => "Een tijdzone is verplicht.",
        RoutineFormWords::ErrOncePast => "Kies een tijd die nog niet voorbij is.",
        RoutineFormWords::ErrCloud => {
            "De cloud kan deze routine nu niet draaien: kies deze computer."
        },
        RoutineFormWords::ErrRowName => "Elke rij met een waarde heeft een naam nodig.",
        RoutineFormWords::ErrRows => "{{rows}}: meer dan één rij heeft deze naam.",
        RoutineFormWords::ErrCredentials => {
            "{{names}}: verlopen of ontbreekt. Sla het opnieuw op bij Inloggegevens."
        },
        RoutineFormWords::CmdSave => "De routine opslaan",
        RoutineFormWords::CmdCancel => "Het routineformulier sluiten",
        RoutineFormWords::CmdDiscard => "De wijzigingen van de routine verwerpen",
        RoutineFormWords::CmdKeep => "De routine verder bewerken",
        RoutineFormWords::CmdManual => "De routine alleen draaien als ik hem start",
        RoutineFormWords::CmdDaily => "De routine elke dag draaien",
        RoutineFormWords::CmdCron => "De cron van de routine schrijven",
        RoutineFormWords::CmdOnce => "De routine eenmalig draaien",
        RoutineFormWords::CmdMonday => "Maandag aan of uit",
        RoutineFormWords::CmdHours => "De cadans in uren tellen",
        RoutineFormWords::CmdAgents => "De agent van de routine kiezen",
        RoutineFormWords::CmdDefaultAgent => "De standaardagent gebruiken",
        RoutineFormWords::CmdModels => "Het model van de routine kiezen",
        RoutineFormWords::CmdDefaultModel => "Het standaardmodel gebruiken",
        RoutineFormWords::CmdUtc => "UTC als tijdzone gebruiken",
        RoutineFormWords::CmdCloud => "De routine in de cloud draaien",
        RoutineFormWords::CmdFirstCredential => "Het eerste inloggegeven koppelen of loskoppelen",
        RoutineFormWords::CmdActive => "De routine aan- of uitzetten",
        RoutineFormWords::CmdAddInput => "Invoer toevoegen",
        RoutineFormWords::CmdRemoveInput => "De eerste invoer verwijderen",
        RoutineFormWords::CmdAddOutput => "Uitvoer toevoegen",
        RoutineFormWords::CmdRemoveOutput => "De eerste uitvoer verwijderen",
        RoutineFormWords::CmdManage => "Inloggegevens openen",
        RoutineFormWords::CmdRetry => "Het routineformulier opnieuw lezen",
    }
}
