//! The cloud chat's words in Dutch.

use super::CloudChatWords;

#[must_use]
pub(super) const fn text(key: CloudChatWords) -> &'static str {
    match key {
        CloudChatWords::Title => "Cloud-chat",
        CloudChatWords::Back => "Terug naar de uitvoering",
        CloudChatWords::You => "Jij",
        CloudChatWords::Cloud => "Cloud",
        CloudChatWords::Working => "Bezig",
        CloudChatWords::Withdrawn => "Ingetrokken voordat Cloud antwoordde",
        CloudChatWords::Withdraw => "Vraag intrekken",
        CloudChatWords::Draft => "Vervolg",
        CloudChatWords::DraftHint => "Vraag Cloud om met deze taak verder te gaan",
        CloudChatWords::Send => "Versturen",
        CloudChatWords::Loading => "Het gesprek van de uitvoering wordt gelezen…",
        CloudChatWords::Empty => "Nog geen berichten.",
        CloudChatWords::Waiting => "Wachten tot Cloud klaar is (poging {{attempt}})",
        CloudChatWords::Unavailable => "Cloud is niet beschikbaar",
        CloudChatWords::Refused => "Cloud heeft dit verzoek geweigerd.",
        CloudChatWords::Unpaid => "Dit account heeft zijn Cloud-tegoed opgebruikt.",
        CloudChatWords::Revoked => "Dit account heeft geen toegang meer tot Cloud.",
        CloudChatWords::Unreachable => "Cloud kon niet worden bereikt.",
        CloudChatWords::Withheld => {
            "Er is geen instantie toegepast, dus dit venster kan Cloud niet bereiken."
        },
        CloudChatWords::Stranded => "Dit antwoord stopte voordat het klaar was.",
        CloudChatWords::Gone => "Dit gesprek staat niet meer op de instantie.",
        CloudChatWords::TryAgain => "Opnieuw proberen",
        CloudChatWords::CmdBack => "Cloud-chat: terug naar de uitvoering",
        CloudChatWords::CmdSend => "Cloud-chat: vervolg versturen",
        CloudChatWords::CmdWithdraw => "Cloud-chat: vraag intrekken",
        CloudChatWords::CmdRetry => "Cloud-chat: opnieuw proberen",
    }
}
