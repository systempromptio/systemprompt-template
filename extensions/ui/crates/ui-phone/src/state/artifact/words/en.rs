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
    }
}
