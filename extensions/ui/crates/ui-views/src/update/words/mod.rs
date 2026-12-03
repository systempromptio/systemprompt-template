//! Every word the update views show, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the update views draw.
    pub(crate) enum UpdateFlowWords {
        PillNew,
        PillDownloading,
        PillDownloadingSoon,
        PillReady,
        PillRequired,
        PillFailed,
        PillInstalling,
        FlowTitle,
        FlowRequiredTitle,
        FlowFrom,
        WhatsNew,
        NotesLoading,
        NotesEmpty,
        NotesOffline,
        NotesRefused,
        NotesFailed,
        Downloading,
        DownloadingSoon,
        Installing,
        Countdown,
        Failed,
        WillTonight,
        WillOnQuit,
        Later,
        Tonight,
        OnQuit,
        RestartNow,
        Retry,
        Close,
        KeepRunning,
        KeepRunningOn,
        KeepRunningOff,
        CloseTitle,
        CloseText,
        CloseKeep,
        CloseQuit,
        AboutVersion,
        AboutChannel,
        AboutCohort,
        AboutFacts,
        AboutCheck,
        AboutChecking,
        AboutInstall,
        AboutDownload,
        AboutCurrent,
        AboutFailed,
        AboutDownloadingVersion,
        AboutAvailable,
        AboutSupport,
        CmdOpen,
        CmdLater,
        CmdTonight,
        CmdOnQuit,
        CmdRestart,
        CmdRetry,
        CmdDownload,
        CmdToggleKeep,
        CmdKeep,
        CmdQuit,
        CmdSupport,
    }
}

impl Catalogue for UpdateFlowWords {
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
    use super::UpdateFlowWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<UpdateFlowWords>();
    }
}
