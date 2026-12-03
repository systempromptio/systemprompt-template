//! The Scheduled host side's words in Dutch.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::NotChanged => "De geplande taak is niet gewijzigd",
        ScheduledHostWords::NotRun => "De taak is niet gestart",
        ScheduledHostWords::CredentialNotChanged => "De referentie is niet gewijzigd",
        ScheduledHostWords::Withheld => {
            "Geen aangemelde instantie bereikt de cloud. Meld je opnieuw aan en probeer het nog eens."
        },
        ScheduledHostWords::Detached => {
            "De takenopslag is nog niet geopend. Wacht even en probeer het opnieuw."
        },
        ScheduledHostWords::Store => {
            "De taak kon niet op deze computer worden opgeslagen. Controleer de vrije schijfruimte en probeer het opnieuw."
        },
        ScheduledHostWords::Gone => "Deze taak is er niet meer. De lijst is opnieuw gelezen.",
        ScheduledHostWords::Cloud => {
            "De cloud heeft niet op het verzoek geantwoord. Probeer het zo opnieuw."
        },
        ScheduledHostWords::LocalRun => {
            "Een taak op deze computer op verzoek uitvoeren is nog niet beschikbaar. Ze loopt op het volgende geplande tijdstip."
        },
        ScheduledHostWords::GrantKind => {
            "Een serverreferentie wordt toegekend vanuit het taakformulier, waar de server wordt genoemd."
        },
        ScheduledHostWords::Reserved => {
            "Die naam is gereserveerd voor de cloudtoegang. Kies een andere naam."
        },
        ScheduledHostWords::OtherKind => {
            "Een referentie met deze naam is van een ander soort. Kies een andere naam."
        },
        ScheduledHostWords::Taken => {
            "Er bestaat al een referentie met deze naam. Vervang die of kies een andere naam."
        },
        ScheduledHostWords::Rejected => {
            "De cloud heeft deze waarde niet geaccepteerd. Controleer die en sla opnieuw op."
        },
        ScheduledHostWords::Invalid => {
            "Sommige velden vragen aandacht. Controleer de naam en de waarde en sla opnieuw op."
        },
        ScheduledHostWords::CronCount => {
            "De planning heeft vijf velden nodig: minuut, uur, dag, maand en weekdag."
        },
        ScheduledHostWords::CronMinute => {
            "Het minutenveld van de planning is niet leesbaar. Gebruik 0 tot 59."
        },
        ScheduledHostWords::CronHour => {
            "Het uurveld van de planning is niet leesbaar. Gebruik 0 tot 23."
        },
        ScheduledHostWords::CronDay => {
            "Het dagveld van de planning is niet leesbaar. Gebruik 1 tot 31."
        },
        ScheduledHostWords::CronMonth => {
            "Het maandveld van de planning is niet leesbaar. Gebruik 1 tot 12."
        },
        ScheduledHostWords::CronWeekday => {
            "Het weekdagveld is niet leesbaar. Gebruik 0 tot 6, zondag eerst."
        },
        ScheduledHostWords::CronNever => {
            "Deze planning komt nooit aan de beurt. Kies een dag die in de maand bestaat."
        },
        ScheduledHostWords::Zone => "De tijdzone is onbekend. Kies er een uit de lijst.",
        ScheduledHostWords::ThisComputer => "Deze computer",
        ScheduledHostWords::Copy => "{{name}} (kopie)",
        ScheduledHostWords::ShowRuns => "Uitvoeringen",
        ScheduledHostWords::ShowPlans => "Plannen",
        ScheduledHostWords::PagesGroup => "Andere pagina's van geplande taken",
        ScheduledHostWords::NotConnected => {
            "Geen verbinding met Cloud. Meld je aan bij een instantie en probeer het opnieuw."
        },
    }
}
