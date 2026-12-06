//! The sidebar foot's words in Dutch.

use super::FootWords;

#[must_use]
pub(super) const fn text(key: FootWords) -> &'static str {
    match key {
        FootWords::StatusPill => "Voet van de zijbalk",
        FootWords::Install => "Update installeren",
        FootWords::Downloading => "Update wordt gedownload",
        FootWords::Connected => "Verbonden",
        FootWords::Canary => "Canary",
        FootWords::Dev => "Dev",
        FootWords::PreviewWithheld => "De statussimulator is er alleen in dev- en canary-builds",
        FootWords::SignInAgain => "Opnieuw aanmelden",
        FootWords::Expiring => "Sessie verloopt binnenkort",
        FootWords::Unreachable => "Instantie niet bereikbaar",
        FootWords::PreviewCommand => "Status voorvertonen",
        FootWords::PreviewNow => "Statusvoorvertoning: {{name}}",
        FootWords::PreviewOff => "Voorvertoning uit: de echte status is terug",
        FootWords::PreviewSimulated => "Een gesimuleerde status: drukken doet niets",
        FootWords::StateAccount => "account vraagt aandacht",
        FootWords::StateInstall => "update klaar om te installeren",
        FootWords::StateDownloading => "update wordt gedownload",
        FootWords::StateConnected => "verbonden",
        FootWords::StateQuiet => "niets te melden",
    }
}
