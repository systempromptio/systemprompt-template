//! What the Governance section says in Dutch.

use super::GovernanceSay;

#[must_use]
pub(super) const fn text(key: GovernanceSay) -> &'static str {
    match key {
        GovernanceSay::SignIn => "Meld je opnieuw aan om governance te lezen.",
        GovernanceSay::Forbidden => "Dit account mag de governance van de instantie niet lezen.",
        GovernanceSay::Policy => "Een beleid van de instantie weigerde het lezen.",
        GovernanceSay::NotServed => "Deze instantie biedt geen governancebeslissingen.",
        GovernanceSay::Limit => {
            "De instantie vroeg dit apparaat te wachten voor het opnieuw leest."
        },
        GovernanceSay::TooOld => "De instantie vereist een nieuwere versie van deze app.",
        GovernanceSay::Unreachable => "De instantie is niet bereikbaar.",
        GovernanceSay::Unreadable => "Het antwoord van de instantie kon niet worden gelezen.",
        GovernanceSay::Status => "De instantie antwoordde {{status}}.",
        GovernanceSay::SettingsUnreadable => {
            "het instellingenbestand {{file}} kon niet worden gelezen"
        },
        GovernanceSay::SettingsInvalid => {
            "het instellingenbestand {{file}} bevat geen geldige toestemmingsregels"
        },
        GovernanceSay::WithheldHere => "{{what}} is nog niet beschikbaar op dit apparaat.",
        GovernanceSay::CanDecisions => "Governancebeslissingen lezen",
        GovernanceSay::CanRules => "De toestemmingsregels openen",
        GovernanceSay::CanAccess => "Toegang vragen",
    }
}
