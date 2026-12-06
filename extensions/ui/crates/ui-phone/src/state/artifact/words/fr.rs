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
        ArtifactPhoneSay::EditOnComputer => {
            "Pour l’instant, les modifications s’enregistrent depuis l’ordinateur ; la connexion de ce téléphone ne peut pas écrire en votre nom."
        },
        ArtifactPhoneSay::SignInAgain => {
            "Votre session a pris fin. Reconnectez-vous, puis réessayez."
        },
        ArtifactPhoneSay::UnknownContext => {
            "L’instance ne reconnaît pas cette conversation comme la vôtre ; ses artefacts conservés ne peuvent pas être lus."
        },
    }
}
