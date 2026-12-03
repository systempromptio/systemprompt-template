//! The Scheduled host side's words in French.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::NotChanged => "La tâche planifiée n'a pas été modifiée",
        ScheduledHostWords::NotRun => "La tâche n'a pas démarré",
        ScheduledHostWords::CredentialNotChanged => "L'identifiant n'a pas été modifié",
        ScheduledHostWords::Withheld => {
            "Aucune instance connectée n'atteint le cloud. Reconnectez-vous, puis réessayez."
        },
        ScheduledHostWords::Detached => {
            "Le stockage des tâches n'est pas encore ouvert. Patientez un instant, puis réessayez."
        },
        ScheduledHostWords::Store => {
            "La tâche n'a pas pu être enregistrée sur cet ordinateur. Vérifiez l'espace disque libre, puis réessayez."
        },
        ScheduledHostWords::Gone => "Cette tâche n'est plus là. La liste a été relue.",
        ScheduledHostWords::Cloud => {
            "Le cloud n'a pas répondu à la demande. Réessayez dans un instant."
        },
        ScheduledHostWords::LocalRun => {
            "Lancer une tâche sur cet ordinateur à la demande n'est pas encore possible. Elle s'exécutera à sa prochaine heure prévue."
        },
        ScheduledHostWords::GrantKind => {
            "Un identifiant de serveur s'accorde depuis le formulaire de la tâche, où son serveur est nommé."
        },
        ScheduledHostWords::Reserved => {
            "Ce nom est réservé à l'accès au cloud. Choisissez un autre nom."
        },
        ScheduledHostWords::OtherKind => {
            "Un identifiant de ce nom est d'un autre type. Choisissez un autre nom."
        },
        ScheduledHostWords::Taken => {
            "Un identifiant de ce nom existe déjà. Remplacez-le ou choisissez un autre nom."
        },
        ScheduledHostWords::Rejected => {
            "Le cloud n'a pas accepté cette valeur. Vérifiez-la, puis enregistrez à nouveau."
        },
        ScheduledHostWords::Invalid => {
            "Certains champs sont à revoir. Vérifiez le nom et la valeur, puis enregistrez à nouveau."
        },
        ScheduledHostWords::CronCount => {
            "La planification demande cinq champs : minute, heure, jour, mois et jour de la semaine."
        },
        ScheduledHostWords::CronMinute => {
            "Le champ des minutes de la planification est illisible. Utilisez 0 à 59."
        },
        ScheduledHostWords::CronHour => {
            "Le champ des heures de la planification est illisible. Utilisez 0 à 23."
        },
        ScheduledHostWords::CronDay => {
            "Le champ du jour de la planification est illisible. Utilisez 1 à 31."
        },
        ScheduledHostWords::CronMonth => {
            "Le champ du mois de la planification est illisible. Utilisez 1 à 12."
        },
        ScheduledHostWords::CronWeekday => {
            "Le champ du jour de la semaine est illisible. Utilisez 0 à 6, dimanche en premier."
        },
        ScheduledHostWords::CronNever => {
            "Cette planification ne revient jamais. Choisissez un jour qui existe dans le mois."
        },
        ScheduledHostWords::Zone => {
            "Le fuseau horaire est inconnu. Choisissez-en un dans la liste."
        },
        ScheduledHostWords::ThisComputer => "Cet ordinateur",
        ScheduledHostWords::Copy => "{{name}} (copie)",
        ScheduledHostWords::ShowRuns => "Exécutions",
        ScheduledHostWords::ShowPlans => "Plans",
        ScheduledHostWords::PagesGroup => "Autres pages des tâches planifiées",
        ScheduledHostWords::NotConnected => {
            "Pas de connexion à Cloud. Connectez-vous à une instance, puis réessayez."
        },
    }
}
