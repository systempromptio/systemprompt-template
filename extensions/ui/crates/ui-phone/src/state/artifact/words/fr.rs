//! The phone's Artifacts words in French.

use super::ArtifactPhoneSay;

#[must_use]
pub(super) const fn text(key: ArtifactPhoneSay) -> &'static str {
    match key {
        ArtifactPhoneSay::OnComputer => {
            "Il se trouve sur l’ordinateur où la conversation a eu lieu ; conservez-le là-bas pour le voir ici."
        },
        ArtifactPhoneSay::KeepHere => {
            "Conservez-le sur l’ordinateur où la conversation a eu lieu ; le téléphone n’en détient pas le contenu."
        },
        ArtifactPhoneSay::PinHere => "Pour l’instant, l’épinglage se fait sur l’ordinateur.",
        ArtifactPhoneSay::SheetTitle => "Exécuter {{label}} ?",
        ArtifactPhoneSay::SheetBody => {
            "{{tool}} sur {{server}} s’exécute avec exactement cette entrée."
        },
        ArtifactPhoneSay::Allow => "Autoriser",
        ArtifactPhoneSay::Deny => "Refuser",
        ArtifactPhoneSay::Version => "Version {{n}}",
    }
}
