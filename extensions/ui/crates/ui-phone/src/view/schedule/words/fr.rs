//! The schedule page's words in French.

use super::ScheduleWords;

#[must_use]
pub(super) const fn text(key: ScheduleWords) -> &'static str {
    match key {
        ScheduleWords::Title => "Planification",
        ScheduleWords::PageLabel => "Planification {{name}}",
        ScheduleWords::Status => "État",
        ScheduleWords::Active => "Active",
        ScheduleWords::Agent => "Agent",
        ScheduleWords::Cadence => "Fréquence",
        ScheduleWords::NextRun => "Prochaine exécution",
        ScheduleWords::NoNextRun => "Aucune exécution prévue",
        ScheduleWords::LastRun => "Dernière exécution",
        ScheduleWords::NeverRan => "Pas encore exécutée",
        ScheduleWords::Pause => "Mettre en pause",
        ScheduleWords::Resume => "Reprendre",
        ScheduleWords::RunNow => "Exécuter maintenant",
        ScheduleWords::Runs => "Exécutions",
        ScheduleWords::AllRuns => "Ouvrir toutes les exécutions",
        ScheduleWords::ScheduleRuns => "Exécutions de cette planification",
        ScheduleWords::RunsNotOffered => {
            "Pas encore proposé sur le téléphone : son client ne sait pas lister les exécutions d’une planification. Ouvrez toutes les exécutions pour les trouver."
        },
        ScheduleWords::Questions => "Questions et réponses",
        ScheduleWords::QuestionsHint => {
            "Une exécution qui pose une question l’affiche sur sa page, avec un champ de réponse dessous."
        },
        ScheduleWords::Answer => "Répondre ici",
        ScheduleWords::AnswerNotOffered => {
            "Pas encore proposé sur le téléphone : son client n’a pas d’appel pour répondre ici à la question d’une exécution planifiée."
        },
        ScheduleWords::Proposals => "Modifications proposées",
        ScheduleWords::ProposalsHint => {
            "Un agent peut proposer de créer, modifier ou supprimer une planification ; la proposition attend votre réponse."
        },
        ScheduleWords::Review => "Examiner une proposition",
        ScheduleWords::ProposalNotOffered => {
            "Pas encore proposé sur le téléphone : son client n’a pas d’appel pour lire, accepter ou refuser une proposition."
        },
        ScheduleWords::Manage => "Gérer",
        ScheduleWords::Edit => "Modifier",
        ScheduleWords::Delete => "Supprimer",
        ScheduleWords::ManageNotOffered => {
            "Pas encore proposé sur le téléphone : son client n’a pas d’appel pour modifier ou supprimer une planification."
        },
        ScheduleWords::Gone => "Cette planification n’est plus listée.",
        ScheduleWords::GoneNext => "Revenez aux planifications pour voir celles qui existent.",
    }
}
