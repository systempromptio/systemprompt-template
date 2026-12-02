//! The docks' words in Dutch.

use super::DockWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: DockWords) -> &'static str {
    match key {
        DockWords::Dock => "Wacht op jou",
        DockWords::Question => "Vraag van de assistent",
        DockWords::Answer => "Beantwoorden",
        DockWords::NextQuestion => "Volgende vraag",
        DockWords::Skip => "Overslaan",
        DockWords::Sending => "Je antwoord wordt verstuurd",
        DockWords::Skipping => "De vraag wordt overgeslagen",
        DockWords::OwnAnswer => "Je eigen antwoord",
        DockWords::OwnPlaceholder => "Of typ je eigen antwoord",
        DockWords::Options => "Opties",
        DockWords::Offline => {
            "Je antwoord blijft bewaard en wordt verstuurd zodra de verbinding terug is."
        },
        DockWords::RefusedTitle => "Antwoord niet vastgelegd",
        DockWords::NextAnswer => "Antwoord opnieuw, of sla de vraag over.",
        DockWords::Show => "Tonen",
        DockWords::BringForward => "Een wachtend verzoek naar voren halen",
        DockWords::Hide => "Het wachtende verzoek laten zakken",
        DockWords::Unhide => "Het wachtende verzoek tonen",
        DockWords::Focus => "Naar het wachtende verzoek",
        DockWords::ApproveHead => "Het wachtende verzoek goedkeuren",
        DockWords::DenyHead => "Het wachtende verzoek weigeren",
        DockWords::PermissionTitle => "Toestemming vereist",
        DockWords::Deny => "Weigeren",
        DockWords::DenyWithReason => "Weigeren met reden",
        DockWords::AllowOnce => "Eén keer toestaan",
        DockWords::AllowAlways => "Altijd toestaan",
        DockWords::ConfirmAlways => "Bevestigen",
        DockWords::Cancel => "Annuleren",
        DockWords::Back => "Terug",
        DockWords::Reason => "Reden van weigering",
        DockWords::ReasonPlaceholder => "Vertel de assistent wat hij in plaats daarvan moet doen",
        DockWords::Queued => {
            "In de wachtrij, niet verstuurd: dit gaat zodra de verbinding terug is. Verloopt het verzoek eerder, dan wordt de aanroep niet uitgevoerd."
        },
        DockWords::NextApproval => "Sta het opnieuw toe of weiger het.",
        DockWords::Previous => "Vorige",
        DockWords::Next => "Volgende",
        DockWords::PreviousNamed => "Vorig wachtend verzoek",
        DockWords::NextNamed => "Volgend wachtend verzoek",
        DockWords::Expand => "Meer tonen",
        DockWords::Collapse => "Minder tonen",
        DockWords::ToggleExpand => "Meer of minder van het wachtende verzoek tonen",
        DockWords::SignInTitle => "Aanmelding verlopen",
        DockWords::SignIn => "Opnieuw aanmelden",
        DockWords::SignInBody => {
            "Je aanmelding is verlopen. Meld je opnieuw aan om verder te werken."
        },
        DockWords::SignInBodyNamed => {
            "Je aanmelding bij {{name}} is verlopen. Meld je opnieuw aan om verder te werken."
        },
        DockWords::OfflineTitle => "Geen verbinding",
        DockWords::OfflineSaved => "Je werk is op dit apparaat bewaard.",
        DockWords::OfflineUnsaved => "Er is niets bewaard sinds de verbinding wegviel.",
        DockWords::QueuedOne => {
            "{{count}} actie wacht om verstuurd te worden zodra de verbinding terug is."
        },
        DockWords::QueuedOther => {
            "{{count}} acties wachten om verstuurd te worden zodra de verbinding terug is."
        },
        DockWords::LoweredOffline => "Geen verbinding. Je kunt verder schrijven.",
        DockWords::LoweredQueued => "Geen verbinding. {{count}} wachten op verzending.",
        DockWords::KeepWriting => "Verder schrijven",
        DockWords::Retry => "Opnieuw proberen",
        DockWords::Retrying => "Opnieuw bezig",
        DockWords::RetryConnection => "De verbinding opnieuw proberen",
        DockWords::RetrySend => "De mislukte verzending opnieuw proberen",
        DockWords::SendFailedTitle => "Niet-verstuurd bericht",
        DockWords::NextSend => "Probeer opnieuw, of bewerk het concept en verstuur het nog eens.",
        DockWords::EditDraft => "Concept bewerken",
        DockWords::Discard => "Verwerpen",
        DockWords::DiscardDraft => "Het niet-verstuurde concept verwerpen",
        DockWords::ReviewTitle => "Teruggezette sessie",
        DockWords::Reverted => {
            "Teruggezet naar een eerder bericht. Een bericht versturen maakt dit definitief."
        },
        DockWords::Restore => "Herstellen",
        DockWords::Restoring => "De sessie wordt hersteld",
        DockWords::NextRestore => {
            "Herstel opnieuw, of schrijf verder om het terugzetten definitief te maken."
        },
        DockWords::SignInPalette => "Opnieuw aanmelden bij de instantie",
        DockWords::EditDraftPalette => "Het niet-verstuurde concept bewerken",
        DockWords::RestorePalette => "De teruggezette sessie herstellen",
        DockWords::SkipPalette => "De wachtende vraag overslaan",
        DockWords::WidenPalette => "Het wachtende verzoek altijd toestaan",
        DockWords::ReasonPalette => "Het wachtende verzoek weigeren met een reden",
        DockWords::AllowNamed => "Eén keer toestaan: {{title}}",
        DockWords::DenyNamed => "Weigeren: {{title}}",
        DockWords::AlwaysNamed => "Altijd toestaan onder {{root}}",
        DockWords::Widens => {
            "Voortaan elk {{permission}}-verzoek onder deze regel toestaan, zonder te vragen?"
        },
        DockWords::Rule => "Je {{permission}}-regel",
        DockWords::QuestionOf => "Vraag {{at}} van {{total}}",
        DockWords::Place => "{{at}} van {{total}}",
        DockWords::AnnounceApproval => "Goedkeuring nodig: {{title}}",
        DockWords::AnnounceQuestion => "De assistent vraagt: {{question}}",
        DockWords::AnnounceNotice => "Melding: {{title}}",
        DockWords::AnnouncePlace => "{{words}}, {{place}} wachtend",
    }
}
