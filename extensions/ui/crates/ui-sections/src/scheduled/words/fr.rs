//! What the Scheduled section says in French.

use super::ScheduledSay;

#[must_use]
pub(super) const fn text(key: ScheduledSay) -> &'static str {
    match key {
        ScheduledSay::NotChanged => "La modification n'a pas été enregistrée",
        ScheduledSay::NotRun => "La tâche n'a pas démarré",
        ScheduledSay::CredentialNotChanged => "L'identifiant n'a pas été modifié",
        ScheduledSay::Unreachable => {
            "Aucune instance connectée n'atteint le cloud. Reconnectez-vous, puis réessayez."
        },
        ScheduledSay::Detached => {
            "Le stockage des tâches n'est pas encore ouvert. Patientez un instant, puis réessayez."
        },
        ScheduledSay::Store => {
            "La tâche n'a pas pu être enregistrée sur cet ordinateur. Vérifiez l'espace disque libre, puis réessayez."
        },
        ScheduledSay::Gone => "Cette tâche n'est plus là. La liste a été relue.",
        ScheduledSay::Cloud => "Le cloud n'a pas répondu à la demande. Réessayez dans un instant.",
        ScheduledSay::LocalRun => {
            "Lancer une tâche sur cet ordinateur à la demande n'est pas encore possible. Elle s'exécutera à sa prochaine heure prévue."
        },
        ScheduledSay::GrantKind => {
            "Un identifiant de serveur s'accorde depuis le formulaire de la tâche, où son serveur est nommé."
        },
        ScheduledSay::Reserved => "Ce nom est réservé à l'accès au cloud. Choisissez un autre nom.",
        ScheduledSay::OtherKind => {
            "Un identifiant de ce nom est d'un autre type. Choisissez un autre nom."
        },
        ScheduledSay::Taken => {
            "Un identifiant de ce nom existe déjà. Remplacez-le ou choisissez un autre nom."
        },
        ScheduledSay::Rejected => {
            "Le cloud n'a pas accepté cette valeur. Vérifiez-la, puis enregistrez à nouveau."
        },
        ScheduledSay::Invalid => {
            "Certains champs sont à revoir. Vérifiez le nom et la valeur, puis enregistrez à nouveau."
        },
        ScheduledSay::CronCount => {
            "La planification demande cinq champs : minute, heure, jour, mois et jour de la semaine."
        },
        ScheduledSay::CronMinute => {
            "Le champ des minutes de la planification est illisible. Utilisez 0 à 59."
        },
        ScheduledSay::CronHour => {
            "Le champ des heures de la planification est illisible. Utilisez 0 à 23."
        },
        ScheduledSay::CronDay => {
            "Le champ du jour de la planification est illisible. Utilisez 1 à 31."
        },
        ScheduledSay::CronMonth => {
            "Le champ du mois de la planification est illisible. Utilisez 1 à 12."
        },
        ScheduledSay::CronWeekday => {
            "Le champ du jour de la semaine est illisible. Utilisez 0 à 6, dimanche en premier."
        },
        ScheduledSay::CronNever => {
            "Cette planification ne revient jamais. Choisissez un jour qui existe dans le mois."
        },
        ScheduledSay::Zone => "Le fuseau horaire est inconnu. Choisissez-en un dans la liste.",
        ScheduledSay::Copy => "{{name}} (copie)",
        ScheduledSay::NotOpened => "La page n'a pas pu être ouverte",
        other => more(other),
    }
}

const fn more(key: ScheduledSay) -> &'static str {
    match key {
        ScheduledSay::WithheldHere => "{{what}} n'est pas encore disponible sur cet appareil.",
        ScheduledSay::CanEdit => "La modification d'une tâche",
        ScheduledSay::CanDelete => "La suppression d'une tâche",
        ScheduledSay::CanDuplicate => "La duplication d'une tâche",
        ScheduledSay::CanMove => "Le déplacement d'une tâche vers cet appareil",
        ScheduledSay::CanCredentials => "La gestion des identifiants",
        ScheduledSay::CanRuns => "L'historique des exécutions",
        ScheduledSay::CanZone => "Le choix d'un fuseau horaire",
        ScheduledSay::CanUnscheduled => "Une tâche sans planification récurrente",
        ScheduledSay::CanModel => "Le choix d'un modèle",
        ScheduledSay::CanIo => "Les entrées et les sorties",
        ScheduledSay::CanStartPaused => "La création d'une tâche en pause",
        ScheduledSay::CanChat => "La création d'une tâche dans un chat",
        ScheduledSay::InstanceSignIn => {
            "L'instance n'accepte plus cette connexion. Reconnectez-vous."
        },
        ScheduledSay::InstanceForbidden => "L'instance ne vous autorise pas à faire cela.",
        ScheduledSay::InstancePolicy => {
            "Une règle de l'instance l'a refusé. Contactez votre administrateur."
        },
        ScheduledSay::InstanceGone => "L'instance n'a plus cet élément. La liste a été relue.",
        ScheduledSay::InstanceLimit => "Une limite de l'instance l'a refusé.",
        ScheduledSay::InstanceTooOld => {
            "Cette application est plus ancienne que ce que l'instance accepte. Mettez-la à jour."
        },
        ScheduledSay::InstanceNetwork => {
            "L'instance est injoignable. Vérifiez la connexion, puis réessayez."
        },
        ScheduledSay::InstanceStatus => {
            "L'instance a répondu par une erreur ({{status}}). Réessayez."
        },
        ScheduledSay::InstanceAnswer => {
            "L'instance a répondu d'une façon que cette application ne lit pas. Réessayez."
        },
        _ => "",
    }
}
