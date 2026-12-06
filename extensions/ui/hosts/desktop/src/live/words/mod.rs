//! Every word the window itself shows (the palette's own entries, the toasts
//! and the update actions), one table per language, so the host holds none.

use systemprompt_ui_views::components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;
#[cfg(test)]
mod tests;

systemprompt_ui_views::components::catalogue_keys! {
    /// A word or sentence the window draws outside the views.
    pub enum HostWords {
        Palette,
        GroupGeneral,
        GroupSettings,
        GroupView,
        ChooseModel,
        SettingsSection,
        LightScheme,
        DarkScheme,
        SignOut,
        PaneBack,
        PaneForward,
        PaneClose,
        Open,
        SendFailed,
        CompactFailed,
        DeleteFailed,
        RevertFailed,
        RestoreFailed,
        RenameFailed,
        SignOutFailed,
        PrefsNotSaved,
        FormFailed,
        LogsNotShown,
        DriveConflict,
        ConflictWords,
        Restart,
        Download,
        TryAgain,
        UpToDate,
        UpdateCheckFailed,
        UpdateDownloadFailed,
        UpdateInstallFailed,
        VersionCurrent,
        VersionReady,
        VersionAvailable,
        UpdatedTo,
        TrayShow,
        TrayNewSession,
        TrayQuit,
        TrayRunningOne,
        TrayRunningOther,
        TrayAwaiting,
        TrayUnreadOne,
        TrayUnreadOther,
        ChooseFolder,
        TrayTooltip,
        FailureCause,
        FailureArguments,
        FailureData,
        FailureDriver,
        FailureWindow,
        FailureLogAt,
        FailureNoLog,
        FailureOpenLog,
        FailureQuit,
    }
}

impl Catalogue for HostWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
