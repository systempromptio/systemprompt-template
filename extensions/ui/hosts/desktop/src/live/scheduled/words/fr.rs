//! The Scheduled host side's words in French.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::ThisComputer => "Cet ordinateur",
        ScheduledHostWords::ShowRuns => "Exécutions",
        ScheduledHostWords::ShowPlans => "Plans",
        ScheduledHostWords::PagesGroup => "Autres pages des tâches planifiées",
        ScheduledHostWords::NotConnected => {
            "Pas de connexion à Cloud. Connectez-vous à une instance, puis réessayez."
        },
    }
}
