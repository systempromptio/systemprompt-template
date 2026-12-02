//! The words of the desktop update: the title bar's pill and its tooltip,
//! the status flyout's two sections, the command table's names, the toasts
//! a manual check raises and the What's New dialog.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word the desktop update shows.
    pub(crate) enum UpdateWords {
        CmdCheck,
        CmdDownload,
        CmdCancel,
        CmdRestart,
        CmdLater,
        CmdNotes,
        GroupUpdates,
        Pill,
        Flyout,
        SyncHeading,
        UpdateHeading,
        CheckNow,
        Checking,
        UpToDate,
        Download,
        Cancel,
        Restart,
        Later,
        Notes,
        TryAgain,
        Unavailable,
        WhatsNewDone,
        WhatsNewMute,
        Current,
        Available,
        Downloading,
        Ready,
        Installing,
        Percent,
        Megabytes,
        Kilobytes,
        DownloadingTip,
        WhatsNew,
        SettingsVersion,
        SettingsChannel,
        AutoDownload,
        AutoDownloadHelp,
        ReleaseNotes,
        ReleaseNotesHelp,
        ActionChecking,
        ActionInstalling,
        NotUpdating,
        ActionDownloading,
    }
}

impl Catalogue for UpdateWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

// Why: the English words the Settings updates section reads until it
// takes the language from its own props.
pub(crate) const fn english(key: UpdateWords) -> &'static str {
    en::text(key)
}

pub(crate) const CHECK_NOW: &str = english(UpdateWords::CheckNow);
pub(crate) const ACTION_CHECKING: &str = english(UpdateWords::ActionChecking);
pub(crate) const CMD_DOWNLOAD: &str = english(UpdateWords::CmdDownload);
pub(crate) const RESTART: &str = english(UpdateWords::Restart);
pub(crate) const ACTION_INSTALLING: &str = english(UpdateWords::ActionInstalling);
pub(crate) const UNAVAILABLE: &str = english(UpdateWords::Unavailable);
pub(crate) const AUTO_DOWNLOAD: &str = english(UpdateWords::AutoDownload);
pub(crate) const AUTO_DOWNLOAD_HELP: &str = english(UpdateWords::AutoDownloadHelp);
pub(crate) const RELEASE_NOTES: &str = english(UpdateWords::ReleaseNotes);
pub(crate) const RELEASE_NOTES_HELP: &str = english(UpdateWords::ReleaseNotesHelp);
pub(crate) const NOT_UPDATING: &str = english(UpdateWords::NotUpdating);
pub(crate) const SETTINGS_VERSION: &str = english(UpdateWords::SettingsVersion);
pub(crate) const SETTINGS_CHANNEL: &str = english(UpdateWords::SettingsChannel);

#[must_use]
pub(crate) fn action_downloading(percent: u8) -> String {
    action_downloading_in(Locale::En, percent)
}

fn said(locale: Locale, key: UpdateWords, name: &'static str, value: &str) -> String {
    key.say(locale, &[(name, value)])
}

#[must_use]
pub(crate) fn current(locale: Locale, version: &str) -> String {
    said(locale, UpdateWords::Current, "version", version)
}

#[must_use]
pub(crate) fn available(locale: Locale, version: &str) -> String {
    said(locale, UpdateWords::Available, "version", version)
}

#[must_use]
pub(crate) fn downloading(locale: Locale, version: &str) -> String {
    said(locale, UpdateWords::Downloading, "version", version)
}

#[must_use]
pub(crate) fn ready(locale: Locale, version: &str) -> String {
    said(locale, UpdateWords::Ready, "version", version)
}

#[must_use]
pub(crate) fn installing(locale: Locale, version: &str) -> String {
    said(locale, UpdateWords::Installing, "version", version)
}

#[must_use]
pub(crate) fn percent(locale: Locale, percent: u8) -> String {
    said(
        locale,
        UpdateWords::Percent,
        "percent",
        &percent.to_string(),
    )
}

// Why: the bar's words beside the percent, in whole megabytes once the
// file is that large and in kilobytes below it.
#[must_use]
pub(crate) fn bytes(locale: Locale, received: u64, total: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * KB;
    let (key, unit) = if total >= MB {
        (UpdateWords::Megabytes, MB)
    } else {
        (UpdateWords::Kilobytes, KB)
    };
    key.say(
        locale,
        &[
            ("received", &(received / unit).to_string()),
            ("total", &total.div_ceil(unit).to_string()),
        ],
    )
}

#[must_use]
pub(crate) fn downloading_tip(locale: Locale, version: &str, percent: u8) -> String {
    UpdateWords::DownloadingTip.say(
        locale,
        &[("version", version), ("percent", &percent.to_string())],
    )
}

#[must_use]
pub(crate) fn whats_new(locale: Locale, version: &str) -> String {
    said(locale, UpdateWords::WhatsNew, "version", version)
}

// Why: the Settings button follows the phase, as OpenCode's does.
#[must_use]
pub(crate) fn action_downloading_in(locale: Locale, percent: u8) -> String {
    said(
        locale,
        UpdateWords::ActionDownloading,
        "percent",
        &percent.to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::UpdateWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<UpdateWords>();
    }
}
