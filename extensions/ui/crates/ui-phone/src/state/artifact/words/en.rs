//! The phone's Artifacts words in English.

use super::ArtifactPhoneSay;

#[must_use]
pub(super) const fn text(key: ArtifactPhoneSay) -> &'static str {
    match key {
        ArtifactPhoneSay::OnComputer => {
            "It is on the computer where the chat ran; keep it there to see it here."
        },
        ArtifactPhoneSay::KeepHere => {
            "Keep it on the computer where the chat ran; the phone does not hold its content."
        },
        ArtifactPhoneSay::PinHere => "Pinning is kept on the computer for now.",
        ArtifactPhoneSay::SheetTitle => "Run {{label}}?",
        ArtifactPhoneSay::SheetBody => "{{tool}} on {{server}} runs with exactly this input.",
        ArtifactPhoneSay::Allow => "Allow",
        ArtifactPhoneSay::Deny => "Deny",
        ArtifactPhoneSay::Version => "Version {{n}}",
        ArtifactPhoneSay::EditOnComputer => {
            "For now, edits are saved from the computer; this phone's sign-in cannot write as you."
        },
        ArtifactPhoneSay::SignInAgain => {
            "Your sign-in has ended. Sign in again, then try once more."
        },
        ArtifactPhoneSay::UnknownContext => {
            "The instance does not know this conversation as yours, so its kept artifacts cannot be read."
        },
    }
}
