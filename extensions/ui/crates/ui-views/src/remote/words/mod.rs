//! Every word the remote control page shows, one table per language, so
//! the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum RemoteWords {
        Title,
        Description,
        Loading,
        Unavailable,
        Offline,
        ToggleTitle,
        ToggleOff,
        ToggleOn,
        ConfirmTitle,
        ConfirmText,
        ConfirmOn,
        Cancel,
        RelayTitle,
        RelayOff,
        RelayIdle,
        RelayConnecting,
        RelayConnected,
        RelayUnreachable,
        RelayRefused,
        RelayInsecure,
        RelayNotOffered,
        ReasonNoRelay,
        ReasonPolicy,
        ReasonSignedOut,
        Retry,
        Pair,
        PairText,
        PairQr,
        PairCode,
        PairCodeTitle,
        PairExpires,
        PairExpired,
        PairRefresh,
        PairCreating,
        PairFailed,
        PairRefused,
        PairClose,
        PairCopy,
        PairCopied,
        PairSteps,
        PairStepOpen,
        PairStepScan,
        PairStepCompare,
        DevicesTitle,
        DevicesEmpty,
        Online,
        OfflineDevice,
        LastSeen,
        NeverSeen,
        Paired,
        Ios,
        Android,
        OtherPlatform,
        Rename,
        RenameField,
        RenameSave,
        RenameEmpty,
        Revoke,
        RevokeTitle,
        RevokeText,
        RevokeAll,
        RevokeAllTitle,
        RevokeAllText,
        SecurityTitle,
        Fingerprint,
        FingerprintHint,
        CanDo,
        CannotDo,
        KeyChangedTitle,
        KeyChangedText,
        KeyChangedAck,
        LiveTitle,
        LiveOne,
        LiveOpen,
        StopSharing,
        CmdToggle,
        CmdConfirm,
        CmdCancel,
        CmdRetry,
        CmdRefresh,
        CmdClosePairing,
        CmdCopy,
        CmdRename,
        CmdSaveRename,
        CmdCancelRename,
        CmdRevoke,
        CmdRevokeAll,
        CmdConfirmRevoke,
        CmdCancelRevoke,
        CmdAcknowledge,
        CmdOpenShared,
        CmdStopSharing,
        PairTextUnnamed,
        PairStepOpenUnnamed,
        RelayConnectingUnnamed,
        RelayConnectedUnnamed,
        RelayNotOfferedUnnamed,
        PairRefusedUnnamed,
        RelayUnreachableUnnamed,
        RelayRefusedUnnamed,
        UnavailableTitle,
        PairNeedsRelay,
        DevicesEmptyTitle,
        LogTitle,
        LogEmptyTitle,
        LogEmpty,
        LogMore,
        CmdShowMoreLog,
        LogPaired,
        LogConnected,
        LogDisconnected,
        LogRevoked,
        LogRefused,
        LogOnce,
        LogTimes,
        LogStamp,
        LogAm,
        LogPm,
        IndicatorOne,
        IndicatorMany,
    }
}

impl RemoteWords {
    // Why: with no instance name known, the sentence names the instance in
    // general instead of leaving its subject blank.
    pub(crate) fn about(self, unnamed: Self, locale: Locale, instance: &str) -> String {
        if instance.trim().is_empty() {
            unnamed.text(locale).to_owned()
        } else {
            self.say(locale, &[("instance", instance)])
        }
    }
}

impl Catalogue for RemoteWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RemoteWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<RemoteWords>();
    }
}
