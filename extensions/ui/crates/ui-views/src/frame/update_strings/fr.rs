//! The desktop update's words in French.

use super::UpdateWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: UpdateWords) -> &'static str {
    match key {
        UpdateWords::CmdCheck => "Rechercher des mises à jour",
        UpdateWords::CmdDownload => "Télécharger la mise à jour",
        UpdateWords::CmdCancel => "Annuler le téléchargement de la mise à jour",
        UpdateWords::CmdRestart => "Redémarrer pour mettre à jour",
        UpdateWords::CmdLater => "Mettre à jour plus tard",
        UpdateWords::CmdNotes => "Notes de version",
        UpdateWords::GroupUpdates => "Mises à jour",
        UpdateWords::Pill => "Mise à jour",
        UpdateWords::Flyout => "Synchronisation et mises à jour",
        UpdateWords::SyncHeading => "Synchronisation",
        UpdateWords::UpdateHeading => "Mises à jour",
        UpdateWords::CheckNow => "Vérifier maintenant",
        UpdateWords::Checking => "Recherche de mises à jour",
        UpdateWords::UpToDate => "À jour",
        UpdateWords::Download => "Télécharger",
        UpdateWords::Cancel => "Annuler",
        UpdateWords::Restart => "Redémarrer pour mettre à jour",
        UpdateWords::Later => "Plus tard",
        UpdateWords::Notes => "Notes de version",
        UpdateWords::TryAgain => "Réessayer",
        UpdateWords::Unavailable => "Mises à jour indisponibles",
        UpdateWords::WhatsNewDone => "Terminé",
        UpdateWords::WhatsNewMute => "Ne plus afficher",
        UpdateWords::Current => "Version {{version}}",
        UpdateWords::Available => "La version {{version}} est disponible",
        UpdateWords::Downloading => "Téléchargement de {{version}}",
        UpdateWords::Ready => "La version {{version}} est prête",
        UpdateWords::Installing => "Installation de {{version}}",
        UpdateWords::Percent => "{{percent}} %",
        UpdateWords::Megabytes => "{{received}} sur {{total}} Mo",
        UpdateWords::Kilobytes => "{{received}} sur {{total}} Ko",
        UpdateWords::DownloadingTip => "Téléchargement de {{version}} : {{percent}} %",
        UpdateWords::WhatsNew => "Nouveautés de la version {{version}}",
        UpdateWords::SettingsVersion => "Version",
        UpdateWords::SettingsChannel => "Canal",
        UpdateWords::AutoDownload => "Télécharger les mises à jour automatiquement",
        UpdateWords::AutoDownloadHelp => {
            "Une nouvelle version se télécharge en arrière-plan ; elle s'installe au redémarrage."
        },
        UpdateWords::ReleaseNotes => "Afficher les notes de version après une mise à jour",
        UpdateWords::ReleaseNotesHelp => {
            "Ce qui a changé, affiché une fois au premier lancement d'une nouvelle version."
        },
        UpdateWords::ActionChecking => "Vérification",
        UpdateWords::ActionInstalling => "Installation",
        UpdateWords::NotUpdating => "Cette version ne se met pas à jour d'elle-même.",
        UpdateWords::ActionDownloading => "Téléchargement {{percent}} %",
    }
}
