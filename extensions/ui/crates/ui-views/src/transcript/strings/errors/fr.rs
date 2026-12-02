//! What a reply's error says in French.

use super::ErrorWords;

#[must_use]
pub(super) const fn text(key: ErrorWords) -> &'static str {
    match key {
        ErrorWords::Details => "Détails",
        ErrorWords::HideDetails => "Masquer les détails",
        ErrorWords::PolicyTitle => "Bloqué par la politique",
        ErrorWords::NextPolicy => {
            "Demandez à un administrateur de modifier la politique, ou essayez autrement."
        },
        ErrorWords::UnreachableTitle => "Gouvernance injoignable",
        ErrorWords::NextUnreachable => {
            "Le service de politiques n’a pas répondu, donc rien n’a été envoyé. Vous n’y êtes pour rien : réessayez dans un instant."
        },
        ErrorWords::NextGovernanceRefused => {
            "Une règle de gouvernance a refusé cette demande. Demandez à un administrateur de modifier la politique, ou essayez autrement."
        },
        ErrorWords::RuleRefused => {
            "La règle {{rule}} a refusé cette demande. Demandez à un administrateur de modifier la politique, ou essayez autrement."
        },
        ErrorWords::NotSent => "Message non envoyé",
        ErrorWords::NextSend => "Votre message est conservé ici. Renvoyez-le quand vous êtes prêt.",
        ErrorWords::SecretFound => "L’analyse des secrets a trouvé : {{what}}.",
        ErrorWords::SecretFoundIn => "L’analyse des secrets a trouvé : {{what}}, dans {{place}}.",
        ErrorWords::AbortedTitle => "Réponse arrêtée",
        ErrorWords::AbortedNext => "Envoyez un message pour continuer.",
        ErrorWords::AuthTitle => "Connexion expirée",
        ErrorWords::AuthNext => "Reconnectez-vous, puis réessayez.",
        ErrorWords::LengthTitle => "Réponse tronquée",
        ErrorWords::LengthNext => "Demandez à l’assistant de continuer.",
        ErrorWords::OverflowTitle => "Conversation trop longue",
        ErrorWords::OverflowNext => "Démarrez une nouvelle session, ou compactez celle-ci.",
        ErrorWords::FilterTitle => "Réponse retenue par le fournisseur",
        ErrorWords::FilterNext => "Reformulez la demande.",
        ErrorWords::ApiTitle => "Fournisseur indisponible",
        ErrorWords::ApiNext => "Réessayez dans un instant.",
        ErrorWords::UnknownTitle => "Réponse interrompue",
        ErrorWords::UnknownNext => "Réessayez le dernier message.",
    }
}
