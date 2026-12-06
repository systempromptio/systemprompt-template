//! The phone's Artifacts words in Dutch.

use super::ArtifactPhoneSay;

#[must_use]
pub(super) const fn text(key: ArtifactPhoneSay) -> &'static str {
    match key {
        ArtifactPhoneSay::OnComputer => {
            "Het staat op de computer waar de chat liep; bewaar het daar om het hier te zien."
        },
        ArtifactPhoneSay::KeepHere => {
            "Bewaar het op de computer waar de chat liep; de telefoon heeft de inhoud niet."
        },
        ArtifactPhoneSay::PinHere => "Vastzetten gebeurt voorlopig op de computer.",
        ArtifactPhoneSay::SheetTitle => "{{label}} uitvoeren?",
        ArtifactPhoneSay::SheetBody => "{{tool}} op {{server}} draait met precies deze invoer.",
        ArtifactPhoneSay::Allow => "Toestaan",
        ArtifactPhoneSay::Deny => "Weigeren",
        ArtifactPhoneSay::Version => "Versie {{n}}",
        ArtifactPhoneSay::EditOnComputer => {
            "Wijzigingen worden voorlopig vanaf de computer opgeslagen; de aanmelding van deze telefoon kan niet namens jou schrijven."
        },
        ArtifactPhoneSay::SignInAgain => {
            "Je aanmelding is verlopen. Meld je opnieuw aan en probeer het nog eens."
        },
        ArtifactPhoneSay::UnknownContext => {
            "De instantie kent dit gesprek niet als het jouwe, dus de bewaarde artefacten kunnen niet worden gelezen."
        },
    }
}
