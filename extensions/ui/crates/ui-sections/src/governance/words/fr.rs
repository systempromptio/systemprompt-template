//! What the Governance section says in French.

use super::GovernanceSay;

#[must_use]
pub(super) const fn text(key: GovernanceSay) -> &'static str {
    match key {
        GovernanceSay::SignIn => "Reconnectez-vous pour lire la gouvernance.",
        GovernanceSay::Forbidden => "Ce compte ne peut pas lire la gouvernance de l'instance.",
        GovernanceSay::Policy => "Une politique de l'instance a refusé la lecture.",
        GovernanceSay::NotServed => "Cette instance ne fournit pas les décisions de gouvernance.",
        GovernanceSay::Limit => "L'instance a demandé à cet appareil d'attendre avant de relire.",
        GovernanceSay::TooOld => "L'instance exige une version plus récente de cette application.",
        GovernanceSay::Unreachable => "L'instance est injoignable.",
        GovernanceSay::Unreadable => "La réponse de l'instance n'a pas pu être lue.",
        GovernanceSay::Status => "L'instance a répondu {{status}}.",
        GovernanceSay::SettingsUnreadable => "le fichier de réglages {{file}} n'a pas pu être lu",
        GovernanceSay::SettingsInvalid => {
            "le fichier de réglages {{file}} ne contient pas de règles d'autorisation valides"
        },
        GovernanceSay::WithheldHere => "{{what}} n'est pas encore disponible sur cet appareil.",
        GovernanceSay::CanDecisions => "La lecture des décisions de gouvernance",
        GovernanceSay::CanRules => "L'ouverture des règles d'autorisation",
        GovernanceSay::CanAccess => "La demande d'accès",
    }
}
