//! The phone's Runs words in Dutch.

use super::PhoneRunsWords;

#[must_use]
pub(super) const fn text(key: PhoneRunsWords) -> &'static str {
    match key {
        PhoneRunsWords::Runs => "Runs",
        PhoneRunsWords::Run => "Run",
        PhoneRunsWords::StartARun => "Een run starten",
        PhoneRunsWords::ShowRuns => "Runs tonen",
        PhoneRunsWords::All => "Alle",
        PhoneRunsWords::Active => "Actief",
        PhoneRunsWords::Finished => "Voltooid",
        PhoneRunsWords::RowLabel => {
            "{{title}}, {{state}}, {{mode}} door {{agent}}, bijgewerkt {{when}}"
        },
        PhoneRunsWords::RowWaiting => ", {{count}} wachten op goedkeuring",
        PhoneRunsWords::StartedTitle => "De run is gestart",
        PhoneRunsWords::StartedBody => {
            "Hij draait op de instantie; het logboek stroomt mee terwijl hij loopt."
        },
        PhoneRunsWords::OpenRun => "Run openen",
        PhoneRunsWords::NoRuns => "Nog geen runs.",
        PhoneRunsWords::RunsAppear => {
            "Runs die hier, op de instantie of vanaf de desktop zijn gestart, verschijnen hier."
        },
        PhoneRunsWords::NoMatch => "Geen runs voldoen aan dit filter.",
        PhoneRunsWords::ChooseAll => "Kies Alle om elke run te zien.",
        PhoneRunsWords::WhatRuns => "runs",
        PhoneRunsWords::ShowOlder => "Oudere runs tonen",
        PhoneRunsWords::EventLabel => "{{kind}}: {{text}} om {{when}}",
        PhoneRunsWords::Refused => "De instantie heeft dat geweigerd",
        PhoneRunsWords::HasFinished => "Deze run is voltooid.",
        PhoneRunsWords::Steer => "De run bijsturen",
        PhoneRunsWords::SteerHint => "Vertel de agent wat hij hierna moet doen",
        PhoneRunsWords::Send => "Versturen",
        PhoneRunsWords::StopHeading => "De run stoppen",
        PhoneRunsWords::CancelAsk => "Deze run annuleren?",
        PhoneRunsWords::CancelBody => "De agent stopt waar hij is.",
        PhoneRunsWords::CancelNext => {
            "Druk nogmaals op Run annuleren om hem te stoppen, of op Terug om hem te laten lopen."
        },
        PhoneRunsWords::CancelRun => "Run annuleren",
        PhoneRunsWords::Cancelling => "De run wordt geannuleerd",
        PhoneRunsWords::HeaderLabel => "{{mode}} door {{agent}}, {{state}}. Gestart {{when}}.",
        PhoneRunsWords::ModeBy => "{{mode}} door {{agent}}",
        PhoneRunsWords::WhatOutputs => "uitvoer",
        PhoneRunsWords::NoOutputs => "Nog geen uitvoer.",
        PhoneRunsWords::OutputsAppear => "Wat de run teruggeeft, verschijnt hier.",
        PhoneRunsWords::Outputs => "Uitvoer",
        PhoneRunsWords::WhatRun => "de run",
        PhoneRunsWords::NothingYet => "Er is nog niets gebeurd.",
        PhoneRunsWords::EventsAppear => {
            "Gebeurtenissen verschijnen hier terwijl de run ze doorstuurt."
        },
        PhoneRunsWords::Log => "Logboek",
        PhoneRunsWords::AddressFault => {
            "Verwijder de gebruikersnaam of het wachtwoord uit het adres. Een run draagt nooit aanmeldgegevens."
        },
        PhoneRunsWords::ModeRemote => "Modus: extern, op de instantie",
        PhoneRunsWords::Unavailable => "Niet beschikbaar",
        PhoneRunsWords::ModeUnavailable => "Modus: extern, niet beschikbaar. {{why}}",
        PhoneRunsWords::Mode => "Modus",
        PhoneRunsWords::StartRefused => "De instantie heeft de run geweigerd",
        PhoneRunsWords::StartRun => "Run starten",
        PhoneRunsWords::Agent => "Agent",
        PhoneRunsWords::Prompt => "Prompt",
        PhoneRunsWords::PromptHint => "Wat moet de agent doen?",
        PhoneRunsWords::Repository => "Repository",
        PhoneRunsWords::RepositoryHint => "Optioneel. De run haalt hem eerst op.",
        PhoneRunsWords::BranchOrTag => "Branch of tag",
        PhoneRunsWords::WhatAgents => "agenten",
        PhoneRunsWords::NoAgent => "Er is geen agent beschikbaar.",
        PhoneRunsWords::AgentsAppear => "Agenten die de instantie aanbiedt, verschijnen hier.",
    }
}
