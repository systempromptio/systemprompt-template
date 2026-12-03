//! What the Notifications section says in Dutch.

use super::NoticesSay;

#[must_use]
pub(super) const fn text(key: NoticesSay) -> &'static str {
    match key {
        NoticesSay::NotServed => "Deze instantie heeft geen meldingenfeed.",
        NoticesSay::Disabled => "Meldingen zijn niet ingeschakeld voor dit apparaat.",
        NoticesSay::Unreachable => "De instantie is niet bereikbaar.",
        NoticesSay::RateLimited => {
            "De instantie vroeg dit apparaat te wachten voordat het opnieuw leest."
        },
        NoticesSay::Declined => "De instantie weigerde je meldingen te delen.",
        NoticesSay::HostWithheld => "De instantie bedient deze app niet.",
        NoticesSay::Unreadable => "Het antwoord van de instantie kon niet worden gelezen.",
        NoticesSay::Gone => "Deze melding staat niet meer op de instantie.",
        NoticesSay::Elsewhere => "een pagina op de instantie",
        NoticesSay::WithheldHere => "{{what}} is nog niet beschikbaar op dit apparaat.",
        NoticesSay::CanFeed => "Meldingen lezen",
        NoticesSay::CanOlder => "Oudere meldingen lezen",
        NoticesSay::CanAccess => "Toegang vragen",
        NoticesSay::CanPush => "Pushmeldingen",
        NoticesSay::CanPushSettings => "De meldingsinstellingen openen",
    }
}
