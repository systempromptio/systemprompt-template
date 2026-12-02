//! The schedule page's words in Dutch.

use super::ScheduleWords;

#[must_use]
pub(super) const fn text(key: ScheduleWords) -> &'static str {
    match key {
        ScheduleWords::Title => "Planning",
        ScheduleWords::PageLabel => "Planning {{name}}",
        ScheduleWords::Status => "Status",
        ScheduleWords::Active => "Actief",
        ScheduleWords::Agent => "Agent",
        ScheduleWords::Cadence => "Frequentie",
        ScheduleWords::NextRun => "Volgende run",
        ScheduleWords::NoNextRun => "Geen run gepland",
        ScheduleWords::LastRun => "Laatste run",
        ScheduleWords::NeverRan => "Nog niet uitgevoerd",
        ScheduleWords::Pause => "Pauzeren",
        ScheduleWords::Resume => "Hervatten",
        ScheduleWords::RunNow => "Nu uitvoeren",
        ScheduleWords::Runs => "Runs",
        ScheduleWords::AllRuns => "Alle runs openen",
        ScheduleWords::ScheduleRuns => "Runs van deze planning",
        ScheduleWords::RunsNotOffered => {
            "Nog niet beschikbaar op de telefoon: de client kan de runs van één planning niet tonen. Open alle runs om ze te vinden."
        },
        ScheduleWords::Questions => "Vragen en antwoorden",
        ScheduleWords::QuestionsHint => {
            "Een run die iets vraagt, toont de vraag op zijn pagina, met een antwoordveld eronder."
        },
        ScheduleWords::Answer => "Hier antwoorden",
        ScheduleWords::AnswerNotOffered => {
            "Nog niet beschikbaar op de telefoon: de client heeft geen aanroep om hier de vraag van een geplande run te beantwoorden."
        },
        ScheduleWords::Proposals => "Voorgestelde wijzigingen",
        ScheduleWords::ProposalsHint => {
            "Een agent kan voorstellen een planning te maken, te wijzigen of te verwijderen; het voorstel wacht op je antwoord."
        },
        ScheduleWords::Review => "Een voorstel bekijken",
        ScheduleWords::ProposalNotOffered => {
            "Nog niet beschikbaar op de telefoon: de client heeft geen aanroep om een voorstel te lezen, te accepteren of af te wijzen."
        },
        ScheduleWords::Manage => "Beheren",
        ScheduleWords::Edit => "Bewerken",
        ScheduleWords::Delete => "Verwijderen",
        ScheduleWords::ManageNotOffered => {
            "Nog niet beschikbaar op de telefoon: de client heeft geen aanroep om een planning te bewerken of te verwijderen."
        },
        ScheduleWords::Gone => "Deze planning staat niet meer in de lijst.",
        ScheduleWords::GoneNext => "Ga terug naar de planningen om te zien welke er zijn.",
    }
}
