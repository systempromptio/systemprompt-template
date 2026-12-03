//! The update views' words in English.

use super::UpdateFlowWords;

#[must_use]
pub(super) const fn text(key: UpdateFlowWords) -> &'static str {
    match key {
        UpdateFlowWords::PillNew => "New version {{version}}",
        UpdateFlowWords::PillDownloading => "Downloading {{version}}: {{percent}}%",
        UpdateFlowWords::PillDownloadingSoon => "Downloading {{version}}",
        UpdateFlowWords::PillReady => "Install and restart",
        UpdateFlowWords::PillRequired => "Restarting to update in {{time}}",
        UpdateFlowWords::PillFailed => "Update failed: retry",
        UpdateFlowWords::PillInstalling => "Installing…",
        UpdateFlowWords::FlowTitle => "Version {{version}} is ready",
        UpdateFlowWords::FlowRequiredTitle => "Version {{version}} is required",
        UpdateFlowWords::FlowFrom => "You have version {{current}}.",
        UpdateFlowWords::WhatsNew => "What is new",
        UpdateFlowWords::NotesLoading => "Loading what is new",
        UpdateFlowWords::NotesEmpty => "This version lists no changes.",
        UpdateFlowWords::NotesOffline => {
            "You are offline: what is new shows once you are back online."
        },
        UpdateFlowWords::NotesRefused => "Your organisation does not show release notes here.",
        UpdateFlowWords::NotesFailed => "What is new did not load: {{reason}}",
        UpdateFlowWords::Downloading => "Downloading: {{percent}}%",
        UpdateFlowWords::DownloadingSoon => "Downloading",
        UpdateFlowWords::Installing => "Installing the update. The app restarts by itself.",
        UpdateFlowWords::Countdown => {
            "This version is required: the app restarts to install it in {{time}}. Save your work."
        },
        UpdateFlowWords::Failed => "The update did not install: {{reason}}",
        UpdateFlowWords::WillTonight => "The update installs tonight, while you are away.",
        UpdateFlowWords::WillOnQuit => "The update installs the next time you quit.",
        UpdateFlowWords::Later => "Later",
        UpdateFlowWords::Tonight => "Tonight",
        UpdateFlowWords::OnQuit => "On quit",
        UpdateFlowWords::RestartNow => "Restart now",
        UpdateFlowWords::Retry => "Try again",
        UpdateFlowWords::Close => "Close",
        UpdateFlowWords::KeepRunning => "Keep running when closed",
        UpdateFlowWords::KeepRunningOn => {
            "Tasks on this device keep running while the window is closed."
        },
        UpdateFlowWords::KeepRunningOff => "Tasks on this device run only while the app is open.",
        UpdateFlowWords::CloseTitle => "{{app}} keeps running",
        UpdateFlowWords::CloseText => {
            "Closing the window leaves {{app}} running, so tasks on this device keep going. Sync, Drive and remote control still stop when you quit. Change this in Settings, Updates."
        },
        UpdateFlowWords::CloseKeep => "Keep running",
        UpdateFlowWords::CloseQuit => "Quit instead",
        UpdateFlowWords::AboutVersion => "Version",
        UpdateFlowWords::AboutChannel => "Channel",
        UpdateFlowWords::AboutCohort => "Rollout group",
        UpdateFlowWords::AboutFacts => "About this version",
        UpdateFlowWords::AboutCheck => "Check for updates",
        UpdateFlowWords::AboutChecking => "Checking…",
        UpdateFlowWords::AboutInstall => "Restart to update",
        UpdateFlowWords::AboutDownload => "Download the update",
        UpdateFlowWords::AboutCurrent => "{{app}} is up to date.",
        UpdateFlowWords::AboutFailed => {
            "{{app}} could not check for updates. Try again in a moment."
        },
        UpdateFlowWords::AboutDownloadingVersion => "Downloading version {{version}}…",
        UpdateFlowWords::AboutAvailable => "Version {{version}} is available.",
        UpdateFlowWords::AboutSupport => "Support",
        UpdateFlowWords::CmdOpen => "Show the update",
        UpdateFlowWords::CmdLater => "Install the update later",
        UpdateFlowWords::CmdTonight => "Install the update tonight",
        UpdateFlowWords::CmdOnQuit => "Install the update on quit",
        UpdateFlowWords::CmdRestart => "Restart to install the update",
        UpdateFlowWords::CmdRetry => "Try the update again",
        UpdateFlowWords::CmdDownload => "Download the update from its release page",
        UpdateFlowWords::CmdToggleKeep => "Keep running when closed, on or off",
        UpdateFlowWords::CmdKeep => "Keep running with the window closed",
        UpdateFlowWords::CmdQuit => "Quit when the window closes",
        UpdateFlowWords::CmdSupport => "Open support",
    }
}
