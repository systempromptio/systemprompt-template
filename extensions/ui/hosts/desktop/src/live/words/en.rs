//! The window's own words in English.

use super::HostWords;

#[must_use]
pub(super) const fn text(key: HostWords) -> &'static str {
    match key {
        HostWords::Palette => "Command palette",
        HostWords::GroupGeneral => "General",
        HostWords::GroupSettings => "Settings",
        HostWords::GroupView => "View",
        HostWords::ChooseModel => "Choose model",
        HostWords::SettingsSection => "Settings: {{section}}",
        HostWords::LightScheme => "Use the light scheme",
        HostWords::DarkScheme => "Use the dark scheme",
        HostWords::SignOut => "Sign out",
        HostWords::PaneBack => "Working pane: Back",
        HostWords::PaneForward => "Working pane: Forward",
        HostWords::PaneClose => "Working pane: Close",
        HostWords::Open => "Open",
        HostWords::SendFailed => "A message was not sent",
        HostWords::CompactFailed => "The session was not compacted",
        HostWords::DeleteFailed => "The session was not deleted",
        HostWords::RevertFailed => "The session was not reverted",
        HostWords::RestoreFailed => "The session was not restored",
        HostWords::RenameFailed => "The session was not renamed",
        HostWords::SignOutFailed => "Sign out did not finish",
        HostWords::PrefsNotSaved => "Your window settings were not saved",
        HostWords::FormFailed => "The form was not sent",
        HostWords::LogsNotShown => "The log folder did not open",
        HostWords::DriveConflict => "A Drive file changed in two places",
        HostWords::ConflictWords => {
            "{{path}} changed here and on the instance. The other copy is kept as {{sibling}}."
        },
        HostWords::Restart => "Restart",
        HostWords::Download => "Download",
        HostWords::TryAgain => "Try again",
        HostWords::UpToDate => "You're up to date",
        HostWords::UpdateCheckFailed => "The update check did not finish",
        HostWords::UpdateDownloadFailed => "The update did not download",
        HostWords::UpdateInstallFailed => "The update was not installed",
        HostWords::VersionCurrent => "Version {{version}} of this app is current.",
        HostWords::VersionReady => "Version {{version}} is ready",
        HostWords::VersionAvailable => "Version {{version}} is available",
        HostWords::UpdatedTo => "Updated to {{version}}",
    }
}
