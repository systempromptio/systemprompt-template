//! The Scheduled host side's words in Dutch.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::ThisComputer => "Deze computer",
        ScheduledHostWords::ShowRuns => "Uitvoeringen",
        ScheduledHostWords::ShowPlans => "Plannen",
        ScheduledHostWords::PagesGroup => "Andere pagina's van geplande taken",
        ScheduledHostWords::NotConnected => {
            "Geen verbinding met Cloud. Meld je aan bij een instantie en probeer het opnieuw."
        },
    }
}
