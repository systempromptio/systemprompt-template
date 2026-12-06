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
    }
}
