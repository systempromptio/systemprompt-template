//! The cloud chat's words in French.

use super::CloudChatWords;

#[must_use]
pub(super) const fn text(key: CloudChatWords) -> &'static str {
    match key {
        CloudChatWords::Title => "Discussion Cloud",
        CloudChatWords::Back => "Retour à l'exécution",
        CloudChatWords::You => "Vous",
        CloudChatWords::Cloud => "Cloud",
        CloudChatWords::Working => "En cours",
        CloudChatWords::Withdrawn => "Retirée avant la réponse de Cloud",
        CloudChatWords::Withdraw => "Retirer la question",
        CloudChatWords::Draft => "Suite",
        CloudChatWords::DraftHint => "Demandez à Cloud de poursuivre cette tâche",
        CloudChatWords::Send => "Envoyer",
        CloudChatWords::Loading => "Lecture de la discussion de l'exécution…",
        CloudChatWords::Empty => "Aucun message pour l'instant.",
        CloudChatWords::Waiting => "En attente que Cloud soit prêt (essai {{attempt}})",
        CloudChatWords::Unavailable => "Cloud n'est pas disponible",
        CloudChatWords::Refused => "Cloud a refusé cette demande.",
        CloudChatWords::Unpaid => "Ce compte a épuisé son quota Cloud.",
        CloudChatWords::Revoked => "Ce compte n'a plus accès à Cloud.",
        CloudChatWords::Unreachable => "Cloud est injoignable.",
        CloudChatWords::Withheld => {
            "Aucune instance n'est appliquée : cette fenêtre ne peut pas joindre Cloud."
        },
        CloudChatWords::Stranded => "Cette réponse s'est arrêtée avant la fin.",
        CloudChatWords::Gone => "Cette discussion n'est plus sur l'instance.",
        CloudChatWords::TryAgain => "Réessayer",
        CloudChatWords::CmdBack => "Discussion Cloud : retour à l'exécution",
        CloudChatWords::CmdSend => "Discussion Cloud : envoyer la suite",
        CloudChatWords::CmdWithdraw => "Discussion Cloud : retirer la question",
        CloudChatWords::CmdRetry => "Discussion Cloud : réessayer",
    }
}
