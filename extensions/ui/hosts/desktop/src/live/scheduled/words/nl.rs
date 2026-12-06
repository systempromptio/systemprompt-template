//! The Scheduled host side's words in Dutch.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::ThisComputer => "Deze computer",
        ScheduledHostWords::ShowRuns => "Uitvoeringen",
        ScheduledHostWords::ShowPlans => "Plannen",
        ScheduledHostWords::PagesGroup => "Andere pagina's van geplande taken",
        ScheduledHostWords::CloudUnavailable => {
            "Cloud is op dit moment niet beschikbaar voor dit account, dus de taak is niet aangemaakt. Bied aan om hem op deze computer aan te maken, of vraag de gebruiker het later opnieuw te proberen."
        },
        ScheduledHostWords::NoEvents => {
            "Hier kan geen gebeurtenis worden gevolgd: geen enkele verbonden server biedt een gebeurtenis die een taak kan volgen. Stel geen gebeurtenistaak voor; stel een planning of een eenmalige taak voor."
        },
        ScheduledHostWords::NotConnected => {
            "Geen verbinding met Cloud. Meld je aan bij een instantie en probeer het opnieuw."
        },
    }
}
