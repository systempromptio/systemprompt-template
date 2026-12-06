//! The Scheduled host side's words in French.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::ThisComputer => "Cet ordinateur",
        ScheduledHostWords::ShowRuns => "Exécutions",
        ScheduledHostWords::ShowPlans => "Plans",
        ScheduledHostWords::PagesGroup => "Autres pages des tâches planifiées",
        ScheduledHostWords::CloudUnavailable => {
            "Cloud n'est pas disponible pour ce compte pour le moment, donc la tache n'a pas ete creee. Propose de la creer sur cet ordinateur, ou demande a l'utilisateur de reessayer plus tard."
        },
        ScheduledHostWords::NoEvents => {
            "Aucun evenement ne peut etre suivi ici : aucun serveur connecte n'offre d'evenement qu'une tache puisse suivre. Ne propose pas de tache sur evenement ; propose une planification ou une tache unique."
        },
        ScheduledHostWords::NotConnected => {
            "Pas de connexion à Cloud. Connectez-vous à une instance, puis réessayez."
        },
    }
}
