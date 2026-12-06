//! Every word the instances views show, one table per language, so the
//! view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum AccountsWords {
        ActionFailed,
        Active,
        Add,
        AddTitle,
        AddBody,
        Cancel,
        Connect,
        Description,
        Dismiss,
        Empty,
        EmptyTitle,
        ExpiryTitle,
        ExpiryBody,
        LapseExpired,
        LapseRevoked,
        LapseRefused,
        LapseSessionEnded,
        List,
        MakeActive,
        Manage,
        NotNow,
        NoticeRegion,
        NoticeExpired,
        NoticeRevoked,
        NoticeRefused,
        NoticeSessionEnded,
        NoticeBody,
        NoticeSessionBody,
        Offline,
        OutcomeDenied,
        OutcomeTimedOut,
        OutcomeUnreachable,
        OutcomeFailed,
        PillChecking,
        PillConnected,
        PillExpiring,
        PillLabel,
        PillMenu,
        PillNone,
        PillSignIn,
        PillSignedOut,
        PillTooOld,
        PillUnreachable,
        ProbeChecking,
        ProbeConnecting,
        ProbeFound,
        ProbeRefused,
        ProbeUnreachable,
        Recheck,
        Remove,
        RemoveTitle,
        RemoveBody,
        Rename,
        RenameEmpty,
        RenameField,
        RenameTaken,
        Renew,
        Retry,
        RowMenu,
        MoveUp,
        MoveDown,
        RowMeta,
        Save,
        SignIn,
        SignInAgain,
        StatusChecking,
        StatusPersonExpired,
        StatusSignedIn,
        StatusSignedInAs,
        StatusSignedOut,
        StatusTooOld,
        StatusUnreachable,
        SwitchInstance,
        SwitchTo,
        Title,
        Unavailable,
        UrlField,
        UrlHint,
        UrlPlaceholder,
        UrlInsecure,
        UrlKnown,
        UrlMalformed,
        Waiting,
        Working,
        CmdAdd,
        CmdCloseAdd,
        CmdCheckUrl,
        CmdConnect,
        CmdActivate,
        CmdSignInAgain,
        CmdCancelSignIn,
        CmdRecheck,
        CmdRename,
        CmdSaveRename,
        CmdCancelRename,
        CmdMoveUp,
        CmdMoveDown,
        CmdMenu,
        CmdCloseMenu,
        CmdRemove,
        CmdConfirmRemove,
        CmdCancelRemove,
        CmdRetry,
        CmdAsk,
        CmdPill,
        CmdClosePill,
        CmdInstances,
        CmdDismiss,
        CmdRenew,
        CmdNotNow,
        LineSynced,
        SyncedJustNow,
        SyncedMinutes,
        SyncedHours,
        SyncedAt,
    }
}

impl Catalogue for AccountsWords {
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
    use systemprompt_ui_components::locale::parity::assert_parity;

    use super::AccountsWords;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<AccountsWords>();
    }
}
