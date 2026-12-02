//! The desktop update's words in Dutch.

use super::UpdateWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: UpdateWords) -> &'static str {
    match key {
        UpdateWords::CmdCheck => "Controleren op updates",
        UpdateWords::CmdDownload => "Update downloaden",
        UpdateWords::CmdCancel => "Downloaden van de update annuleren",
        UpdateWords::CmdRestart => "Opnieuw starten om bij te werken",
        UpdateWords::CmdLater => "Later bijwerken",
        UpdateWords::CmdNotes => "Releaseopmerkingen",
        UpdateWords::GroupUpdates => "Updates",
        UpdateWords::Pill => "Update",
        UpdateWords::Flyout => "Synchronisatie en updates",
        UpdateWords::SyncHeading => "Synchronisatie",
        UpdateWords::UpdateHeading => "Updates",
        UpdateWords::CheckNow => "Nu controleren",
        UpdateWords::Checking => "Zoeken naar updates",
        UpdateWords::UpToDate => "Bijgewerkt",
        UpdateWords::Download => "Downloaden",
        UpdateWords::Cancel => "Annuleren",
        UpdateWords::Restart => "Opnieuw starten om bij te werken",
        UpdateWords::Later => "Later",
        UpdateWords::Notes => "Releaseopmerkingen",
        UpdateWords::TryAgain => "Opnieuw proberen",
        UpdateWords::Unavailable => "Updates niet beschikbaar",
        UpdateWords::WhatsNewDone => "Klaar",
        UpdateWords::WhatsNewMute => "Niet meer tonen",
        UpdateWords::Current => "Versie {{version}}",
        UpdateWords::Available => "Versie {{version}} is beschikbaar",
        UpdateWords::Downloading => "{{version}} downloaden",
        UpdateWords::Ready => "Versie {{version}} is klaar",
        UpdateWords::Installing => "{{version}} installeren",
        UpdateWords::Percent => "{{percent}}%",
        UpdateWords::Megabytes => "{{received}} van {{total}} MB",
        UpdateWords::Kilobytes => "{{received}} van {{total}} KB",
        UpdateWords::DownloadingTip => "{{version}} downloaden: {{percent}}%",
        UpdateWords::WhatsNew => "Nieuw in {{version}}",
        UpdateWords::SettingsVersion => "Versie",
        UpdateWords::SettingsChannel => "Kanaal",
        UpdateWords::AutoDownload => "Updates automatisch downloaden",
        UpdateWords::AutoDownloadHelp => {
            "Een nieuwe versie wordt op de achtergrond gedownload en geïnstalleerd wanneer je opnieuw start."
        },
        UpdateWords::ReleaseNotes => "Releaseopmerkingen tonen na een update",
        UpdateWords::ReleaseNotesHelp => {
            "Wat er veranderd is, eenmalig getoond bij de eerste start van een nieuwe versie."
        },
        UpdateWords::ActionChecking => "Controleren",
        UpdateWords::ActionInstalling => "Installeren",
        UpdateWords::NotUpdating => "Deze versie werkt zichzelf niet bij.",
        UpdateWords::ActionDownloading => "Downloaden {{percent}}%",
    }
}
