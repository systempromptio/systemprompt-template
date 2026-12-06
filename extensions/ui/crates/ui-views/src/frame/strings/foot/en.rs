//! The sidebar foot's words in English.

use super::FootWords;

#[must_use]
pub(super) const fn text(key: FootWords) -> &'static str {
    match key {
        FootWords::StatusPill => "The foot of the sidebar",
        FootWords::Install => "Install update",
        FootWords::Downloading => "Downloading update",
        FootWords::Connected => "Connected",
        FootWords::Canary => "Canary",
        FootWords::Dev => "Dev",
        FootWords::PreviewWithheld => "The status simulator is only in dev and canary builds",
        FootWords::SignInAgain => "Sign in again",
        FootWords::Expiring => "Session ends soon",
        FootWords::Unreachable => "Instance not reachable",
        FootWords::PreviewCommand => "Preview status",
        FootWords::PreviewNow => "Status preview: {{name}}",
        FootWords::PreviewOff => "Status preview off: the real status is back",
        FootWords::PreviewSimulated => "A simulated status: pressing it does nothing",
        FootWords::StateAccount => "account needs attention",
        FootWords::StateInstall => "update ready to install",
        FootWords::StateDownloading => "update downloading",
        FootWords::StateConnected => "connected",
        FootWords::StateQuiet => "nothing to report",
    }
}
