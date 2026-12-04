//! The live session's words in Dutch.

use super::CollabWords;

#[must_use]
pub(super) const fn text(key: CollabWords) -> &'static str {
    match key {
        CollabWords::Connecting => "Verbinden met het live document",
        CollabWords::Saved => "Opgeslagen",
        CollabWords::Saving => "Opslaan…",
        CollabWords::Unsaved => "Niet-opgeslagen wijzigingen",
        CollabWords::Contended => "Anderen slaan ook op: die van jou volgen zo",
        CollabWords::CatchingUp => "Bijwerken…",
        CollabWords::Reconnecting => "Opnieuw verbinden…",
        CollabWords::Offline => "Offline",
        CollabWords::OfflineWaiting => {
            "Offline: {{count}} wijzigingen wachten om verstuurd te worden"
        },
        CollabWords::Refused => "Wijziging geweigerd: opnieuw geladen",
        CollabWords::RefusedCause => {
            "De server weigerde je laatste wijziging, dus het document is zonder die wijziging opnieuw geladen."
        },
        CollabWords::AccessChanged => {
            "Je toegang is gewijzigd; niet-verstuurde wijzigingen zijn niet bewaard"
        },
        CollabWords::AccessChangedCause => {
            "Terwijl je weg was is je toegang tot dit document gewijzigd en kun je niet meer bewerken."
        },
        CollabWords::Revoked => "Toegang ingetrokken",
        CollabWords::RevokedCause => {
            "Je hebt geen toegang meer tot dit document. Nog niet opgeslagen wijzigingen zijn niet bewaard."
        },
        CollabWords::Unavailable => "Bewerken is niet beschikbaar met deze aanmelding.",
        CollabWords::UnavailableCause => {
            "Meld je aan met je eigen account om dit document hier te bewerken. Je kunt het intussen blijven lezen."
        },
        CollabWords::SignIn => "Aanmelden met je eigen account",
        CollabWords::ReadOnly => "Je kunt dit document lezen, niet bewerken.",
        CollabWords::CommentOnly => "Je kunt op dit document reageren, niet bewerken.",
        CollabWords::TryNow => "Nu proberen",
        CollabWords::HereNow => "Nu hier: {{names}}",
        CollabWords::MoreHere => "+{{count}}",
        CollabWords::Editing => "bewerkt",
        CollabWords::Commenting => "reageert",
        CollabWords::Viewing => "bekijkt",
        CollabWords::Face => "{{name}} ({{state}})",
        CollabWords::FacePlace => "{{name}} ({{state}}), bij “{{place}}”",
        CollabWords::Assistant => "Claude Code voor {{name}}",
        CollabWords::CaretHere => "{{name}} is hier",
        CollabWords::CmdRetry => "Nu opnieuw verbinden met het live document",
        CollabWords::CmdFollow => "Ga naar waar deze persoon in het document is",
        CollabWords::CmdSignIn => "Aanmelden met je eigen account om dit document te bewerken",
    }
}
