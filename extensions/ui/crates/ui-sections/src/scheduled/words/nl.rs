//! What the Scheduled section says in Dutch.

use super::ScheduledSay;

#[must_use]
pub(super) const fn text(key: ScheduledSay) -> &'static str {
    match key {
        ScheduledSay::NotChanged => "De wijziging is niet opgeslagen",
        ScheduledSay::NotRun => "De taak is niet gestart",
        ScheduledSay::CredentialNotChanged => "De referentie is niet gewijzigd",
        ScheduledSay::Unreachable => {
            "Geen aangemelde instantie bereikt de cloud. Meld je opnieuw aan en probeer het nog eens."
        },
        ScheduledSay::Detached => {
            "De takenopslag is nog niet geopend. Wacht even en probeer het opnieuw."
        },
        ScheduledSay::Store => {
            "De taak kon niet op deze computer worden opgeslagen. Controleer de vrije schijfruimte en probeer het opnieuw."
        },
        ScheduledSay::Gone => "Deze taak is er niet meer. De lijst is opnieuw gelezen.",
        ScheduledSay::Cloud => {
            "De cloud heeft niet op het verzoek geantwoord. Probeer het zo opnieuw."
        },
        ScheduledSay::LocalRun => {
            "Een taak op deze computer op verzoek uitvoeren is nog niet beschikbaar. Ze loopt op het volgende geplande tijdstip."
        },
        ScheduledSay::GrantKind => {
            "Een serverreferentie wordt toegekend vanuit het taakformulier, waar de server wordt genoemd."
        },
        ScheduledSay::Reserved => {
            "Die naam is gereserveerd voor de cloudtoegang. Kies een andere naam."
        },
        ScheduledSay::OtherKind => {
            "Een referentie met deze naam is van een ander soort. Kies een andere naam."
        },
        ScheduledSay::Taken => {
            "Er bestaat al een referentie met deze naam. Vervang die of kies een andere naam."
        },
        ScheduledSay::Rejected => {
            "De cloud heeft deze waarde niet geaccepteerd. Controleer die en sla opnieuw op."
        },
        ScheduledSay::Invalid => {
            "Sommige velden vragen aandacht. Controleer de naam en de waarde en sla opnieuw op."
        },
        ScheduledSay::CronCount => {
            "De planning heeft vijf velden nodig: minuut, uur, dag, maand en weekdag."
        },
        ScheduledSay::CronMinute => {
            "Het minutenveld van de planning is niet leesbaar. Gebruik 0 tot 59."
        },
        ScheduledSay::CronHour => "Het uurveld van de planning is niet leesbaar. Gebruik 0 tot 23.",
        ScheduledSay::CronDay => "Het dagveld van de planning is niet leesbaar. Gebruik 1 tot 31.",
        ScheduledSay::CronMonth => {
            "Het maandveld van de planning is niet leesbaar. Gebruik 1 tot 12."
        },
        ScheduledSay::CronWeekday => {
            "Het weekdagveld is niet leesbaar. Gebruik 0 tot 6, zondag eerst."
        },
        ScheduledSay::CronNever => {
            "Deze planning komt nooit aan de beurt. Kies een dag die in de maand bestaat."
        },
        ScheduledSay::Zone => "De tijdzone is onbekend. Kies er een uit de lijst.",
        ScheduledSay::Copy => "{{name}} (kopie)",
        ScheduledSay::NotOpened => "De pagina kon niet worden geopend",
        other => more(other),
    }
}

const fn more(key: ScheduledSay) -> &'static str {
    match key {
        ScheduledSay::WithheldHere => "{{what}} is nog niet beschikbaar op dit apparaat.",
        ScheduledSay::CanEdit => "Een taak bewerken",
        ScheduledSay::CanDelete => "Een taak verwijderen",
        ScheduledSay::CanDuplicate => "Een taak dupliceren",
        ScheduledSay::CanMove => "Een taak naar dit apparaat verplaatsen",
        ScheduledSay::CanCredentials => "Referenties beheren",
        ScheduledSay::CanRuns => "De uitvoeringsgeschiedenis",
        ScheduledSay::CanZone => "Een tijdzone kiezen",
        ScheduledSay::CanUnscheduled => "Een taak zonder terugkerende planning",
        ScheduledSay::CanModel => "Een model kiezen",
        ScheduledSay::CanIo => "Invoer en uitvoer",
        ScheduledSay::CanStartPaused => "Een taak aanmaken die gepauzeerd begint",
        ScheduledSay::CanChat => "Een taak maken in een chat",
        ScheduledSay::InstanceSignIn => {
            "De instantie accepteert deze aanmelding niet meer. Meld je opnieuw aan."
        },
        ScheduledSay::InstanceForbidden => "De instantie staat dit voor jou niet toe.",
        ScheduledSay::InstancePolicy => {
            "Een beleid van de instantie heeft dit geweigerd. Vraag het je beheerder."
        },
        ScheduledSay::InstanceGone => {
            "De instantie heeft dit niet meer. De lijst is opnieuw gelezen."
        },
        ScheduledSay::InstanceLimit => "Een limiet van de instantie heeft dit geweigerd.",
        ScheduledSay::InstanceTooOld => {
            "Deze app is ouder dan de instantie accepteert. Werk de app bij."
        },
        ScheduledSay::InstanceNetwork => {
            "De instantie is niet bereikbaar. Controleer de verbinding en probeer het opnieuw."
        },
        ScheduledSay::InstanceStatus => {
            "De instantie antwoordde met een fout ({{status}}). Probeer het opnieuw."
        },
        ScheduledSay::InstanceAnswer => {
            "De instantie antwoordde op een manier die deze app niet leest. Probeer het opnieuw."
        },
        _ => "",
    }
}
