//! The phone's Artifacts words in Spanish.

use super::ArtifactPhoneSay;

#[must_use]
pub(super) const fn text(key: ArtifactPhoneSay) -> &'static str {
    match key {
        ArtifactPhoneSay::OnComputer => {
            "Está en el ordenador donde se abrió el chat; consérvalo allí para verlo aquí."
        },
        ArtifactPhoneSay::KeepHere => {
            "Consérvalo en el ordenador donde se abrió el chat; el teléfono no guarda su contenido."
        },
        ArtifactPhoneSay::PinHere => "Por ahora, fijar se hace en el ordenador.",
        ArtifactPhoneSay::SheetTitle => "¿Ejecutar {{label}}?",
        ArtifactPhoneSay::SheetBody => {
            "{{tool}} en {{server}} se ejecuta exactamente con esta entrada."
        },
        ArtifactPhoneSay::Allow => "Permitir",
        ArtifactPhoneSay::Deny => "Denegar",
        ArtifactPhoneSay::Version => "Versión {{n}}",
        ArtifactPhoneSay::EditOnComputer => {
            "Por ahora, los cambios se guardan desde el ordenador; el inicio de sesión de este teléfono no puede escribir en tu nombre."
        },
        ArtifactPhoneSay::SignInAgain => {
            "Tu sesión ha terminado. Inicia sesión de nuevo y vuelve a intentarlo."
        },
        ArtifactPhoneSay::UnknownContext => {
            "La instancia no reconoce esta conversación como tuya, así que no se pueden leer sus artefactos guardados."
        },
    }
}
