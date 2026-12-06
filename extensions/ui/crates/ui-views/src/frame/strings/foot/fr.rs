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
    }
}
