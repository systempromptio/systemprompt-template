//! The sync line's words in Dutch.

use super::SyncWords;

#[must_use]
pub(super) const fn text(key: SyncWords) -> &'static str {
    match key {
        SyncWords::AgoNow => "zojuist",
        SyncWords::AgoMinutes => "{{count}} min geleden",
        SyncWords::AgoHours => "{{count}} u geleden",
        SyncWords::AgoDays => "{{count}} d geleden",
        SyncWords::CauseUnreachable => "de instantie is onbereikbaar",
        SyncWords::CauseRateLimited => "de instantie beperkt het aantal verzoeken",
        SyncWords::CauseRefused => "de instantie weigerde het inloggen",
        SyncWords::CauseKeyChanged => "de sleutel van de instantie is gewijzigd",
        SyncWords::CauseBadSignature => "een handtekening kon niet worden geverifieerd",
        SyncWords::CauseStale => "de instantie stuurde verouderde gegevens",
        SyncWords::CauseInvalid => "de instantie stuurde gegevens die niet te lezen waren",
        SyncWords::CauseInsecure => "de verbinding is niet beveiligd",
        SyncWords::CauseService => "de instantie had een fout",
        SyncWords::CauseNoHost => "de instantie biedt de desktopapp niet aan",
        SyncWords::CauseNotEnabled => "de desktopapp is niet ingeschakeld voor dit account",
        SyncWords::OfflineSinceCause => "Offline sinds {{ago}}: {{cause}}",
        SyncWords::FailedCause => "Synchronisatie mislukt {{ago}}: {{cause}}",
        SyncWords::Inactive => "Niet de actieve instantie",
        SyncWords::NoSync => "Nog niet gesynchroniseerd",
        SyncWords::Waiting => "Wachten op synchronisatie",
        SyncWords::Syncing => "Synchroniseren",
        SyncWords::Synced => "Gesynchroniseerd {{ago}}",
        SyncWords::OfflineSince => "Offline sinds {{ago}}",
        SyncWords::SyncFailed => "Synchronisatie mislukt {{ago}}",
        SyncWords::FixRetry => "Opnieuw",
        SyncWords::FixSignIn => "Inloggen",
        SyncWords::FixReviewKey => "Sleutel bekijken",
        SyncWords::FixDetails => "Details",
        SyncWords::InstanceWithHost => "{{label}} ({{host}})",
    }
}
