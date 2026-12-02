//! The sync line's words in English.

use super::SyncWords;

#[must_use]
pub(super) const fn text(key: SyncWords) -> &'static str {
    match key {
        SyncWords::AgoNow => "just now",
        SyncWords::AgoMinutes => "{{count}} min ago",
        SyncWords::AgoHours => "{{count}} h ago",
        SyncWords::AgoDays => "{{count}} d ago",
        SyncWords::CauseUnreachable => "the instance is unreachable",
        SyncWords::CauseRateLimited => "the instance is rate limiting",
        SyncWords::CauseRefused => "the instance refused the sign-in",
        SyncWords::CauseKeyChanged => "the instance's key changed",
        SyncWords::CauseBadSignature => "a signature did not verify",
        SyncWords::CauseStale => "the instance sent stale data",
        SyncWords::CauseInvalid => "the instance sent data that did not parse",
        SyncWords::CauseInsecure => "the connection is not secure",
        SyncWords::CauseService => "the instance had an error",
        SyncWords::CauseNoHost => "the instance does not serve the desktop app",
        SyncWords::CauseNotEnabled => "the desktop app is not enabled for this account",
        SyncWords::OfflineSinceCause => "Offline since {{ago}}: {{cause}}",
        SyncWords::FailedCause => "Sync failed {{ago}}: {{cause}}",
        SyncWords::Inactive => "Not the active instance",
        SyncWords::NoSync => "Not synced yet",
        SyncWords::Waiting => "Waiting to sync",
        SyncWords::Syncing => "Syncing",
        SyncWords::Synced => "Synced {{ago}}",
        SyncWords::OfflineSince => "Offline since {{ago}}",
        SyncWords::SyncFailed => "Sync failed {{ago}}",
        SyncWords::FixRetry => "Retry",
        SyncWords::FixSignIn => "Sign in",
        SyncWords::FixReviewKey => "Review key",
        SyncWords::FixDetails => "Details",
        SyncWords::InstanceWithHost => "{{label}} ({{host}})",
    }
}
