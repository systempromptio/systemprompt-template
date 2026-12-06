//! The sidebar foot's words in French.

use super::FootWords;

#[must_use]
pub(super) const fn text(key: FootWords) -> &'static str {
    match key {
        FootWords::StatusPill => "Pied de la barre latérale",
        FootWords::Install => "Installer la mise à jour",
        FootWords::Downloading => "Téléchargement de la mise à jour",
        FootWords::Connected => "Connecté",
        FootWords::Canary => "Canary",
        FootWords::Dev => "Dév",
        FootWords::PreviewWithheld => {
            "Le simulateur d’état n’existe que dans les versions dev et canary"
        },
        FootWords::SignInAgain => "Se reconnecter",
        FootWords::Expiring => "La session se termine bientôt",
        FootWords::Unreachable => "Instance injoignable",
        FootWords::PreviewCommand => "Prévisualiser l'état",
        FootWords::PreviewNow => "Aperçu de l'état : {{name}}",
        FootWords::PreviewOff => "Aperçu désactivé : l'état réel revient",
        FootWords::PreviewSimulated => "Un état simulé : appuyer ne fait rien",
        FootWords::StateAccount => "le compte demande votre attention",
        FootWords::StateInstall => "mise à jour prête à installer",
        FootWords::StateDownloading => "mise à jour en téléchargement",
        FootWords::StateConnected => "connecté",
        FootWords::StateQuiet => "rien à signaler",
    }
}
