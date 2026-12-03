//! What the Notifications section says in French.

use super::NoticesSay;

#[must_use]
pub(super) const fn text(key: NoticesSay) -> &'static str {
    match key {
        NoticesSay::NotServed => "Cette instance n'a pas de flux de notifications.",
        NoticesSay::Disabled => "Les notifications ne sont pas activées pour cet appareil.",
        NoticesSay::Unreachable => "L'instance est injoignable.",
        NoticesSay::RateLimited => {
            "L'instance a demandé à cet appareil d'attendre avant de relire."
        },
        NoticesSay::Declined => "L'instance a refusé de partager vos notifications.",
        NoticesSay::HostWithheld => "L'instance ne sert pas cette application.",
        NoticesSay::Unreadable => "La réponse de l'instance n'a pas pu être lue.",
        NoticesSay::Gone => "Cette notification n'est plus sur l'instance.",
        NoticesSay::Elsewhere => "une page de l'instance",
        NoticesSay::WithheldHere => "{{what}} n'est pas encore disponible sur cet appareil.",
        NoticesSay::CanFeed => "La lecture des notifications",
        NoticesSay::CanOlder => "La lecture des notifications plus anciennes",
        NoticesSay::CanAccess => "La demande d'accès",
        NoticesSay::CanPush => "Les notifications push",
        NoticesSay::CanPushSettings => "L'ouverture des réglages de notifications",
    }
}
