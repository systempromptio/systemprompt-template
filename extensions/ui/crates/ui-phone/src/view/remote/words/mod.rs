//! Every word the remote pages show, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the remote pages draw.
    pub(crate) enum PhoneRemoteWords {
        Title,
        PairTitle,
        PairLead,
        Scan,
        CodeLabel,
        CodePlaceholder,
        ReadCode,
        Reading,
        ConfirmTitle,
        ConfirmLead,
        Instance,
        Fingerprint,
        NameLabel,
        NamePlaceholder,
        Pair,
        Cancel,
        Pairing,
        FailedTitle,
        Expired,
        AlreadyUsed,
        WrongInstance,
        RelayUnreachable,
        Unreadable,
        CameraDenied,
        TryAgain,
        Desktops,
        NoDesktops,
        Online,
        NotOnline,
        LastSeen,
        Rename,
        RenameLabel,
        Save,
        Unpair,
        UnpairTitle,
        UnpairLead,
        Keep,
        Loading,
        Offline,
        Refused,
        LoadFailed,
        Retry,
        Back,
        Sessions,
        NoSessions,
        Connecting,
        Reconnecting,
        LinkOffline,
        Gone,
        Working,
        NeedsYou,
        Done,
        Error,
        Background,
        Updated,
        You,
        Thinking,
        Thought,
        ThoughtPlain,
        Tools,
        ToolsRunning,
        ToolsFailed,
        ToolLine,
        ToolRunning,
        ToolDone,
        ToolError,
        Question,
        ReplyLabel,
        ReplyPlaceholder,
        Answer,
        Dismiss,
        Answered,
        Permission,
        Approve,
        Deny,
        Interrupted,
        TurnFailed,
        Composer,
        ComposerPlaceholder,
        Stop,
        Opening,
        Empty,
        Unknown,
        RenameUnoffered,
        Revoked,
        KeyChanged,
        NotPaired,
        DesktopRefused,
        LinkFailed,
        PairAgain,
    }
}

impl Catalogue for PhoneRemoteWords {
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
    use super::PhoneRemoteWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<PhoneRemoteWords>();
    }
}
