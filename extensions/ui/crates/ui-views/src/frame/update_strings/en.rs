//! The desktop update's words in English.

use super::UpdateWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: UpdateWords) -> &'static str {
    match key {
        UpdateWords::CmdCheck => "Check for updates",
        UpdateWords::CmdDownload => "Download update",
        UpdateWords::CmdCancel => "Cancel update download",
        UpdateWords::CmdRestart => "Restart to update",
        UpdateWords::CmdLater => "Update later",
        UpdateWords::CmdNotes => "Release notes",
        UpdateWords::GroupUpdates => "Updates",
        UpdateWords::Pill => "Update",
        UpdateWords::Flyout => "Sync and updates",
        UpdateWords::SyncHeading => "Sync",
        UpdateWords::UpdateHeading => "Updates",
        UpdateWords::CheckNow => "Check now",
        UpdateWords::Checking => "Checking for updates",
        UpdateWords::UpToDate => "Up to date",
        UpdateWords::Download => "Download",
        UpdateWords::Cancel => "Cancel",
        UpdateWords::Restart => "Restart to update",
        UpdateWords::Later => "Later",
        UpdateWords::Notes => "Release notes",
        UpdateWords::TryAgain => "Try again",
        UpdateWords::Unavailable => "Updates unavailable",
        UpdateWords::WhatsNewDone => "Done",
        UpdateWords::WhatsNewMute => "Don't show these again",
        UpdateWords::Current => "Version {{version}}",
        UpdateWords::Available => "Version {{version}} is available",
        UpdateWords::Downloading => "Downloading {{version}}",
        UpdateWords::Ready => "Version {{version}} is ready",
        UpdateWords::Installing => "Installing {{version}}",
        UpdateWords::Percent => "{{percent}}%",
        UpdateWords::Megabytes => "{{received}} of {{total}} MB",
        UpdateWords::Kilobytes => "{{received}} of {{total}} KB",
        UpdateWords::DownloadingTip => "Downloading {{version}}: {{percent}}%",
        UpdateWords::WhatsNew => "What's new in {{version}}",
        UpdateWords::SettingsVersion => "Version",
        UpdateWords::SettingsChannel => "Channel",
        UpdateWords::AutoDownload => "Download updates automatically",
        UpdateWords::AutoDownloadHelp => {
            "A new version downloads in the background; it installs when you restart."
        },
        UpdateWords::ReleaseNotes => "Show release notes after an update",
        UpdateWords::ReleaseNotesHelp => {
            "What changed, shown once on the first launch of a new version."
        },
        UpdateWords::ActionChecking => "Checking",
        UpdateWords::ActionInstalling => "Installing",
        UpdateWords::NotUpdating => "This build does not update itself.",
        UpdateWords::ActionDownloading => "Downloading {{percent}}%",
    }
}
