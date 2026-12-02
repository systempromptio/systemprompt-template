//! The credentials pane's words in Dutch.

use super::CredentialsWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: CredentialsWords) -> &'static str {
    match key {
        CredentialsWords::Title => "Inloggegevens",
        CredentialsWords::Description => {
            "De inloggegevens die je routines gebruiken om een repository te klonen of een MCP-server te bereiken. Een geheim wordt na het opslaan nooit meer getoond."
        },
        CredentialsWords::Saved => "Je inloggegevens · {{count}}",
        CredentialsWords::Empty => "Nog geen inloggegevens opgeslagen.",
        CredentialsWords::Loading => "Je inloggegevens worden gelezen.",
        CredentialsWords::Offline => {
            "Je bent offline. Je inloggegevens verschijnen weer als je terug bent."
        },
        CredentialsWords::Refused => "Niet toegestaan: {{reason}}",
        CredentialsWords::Failed => "Je inloggegevens konden niet worden gelezen: {{cause}}",
        CredentialsWords::Retry => "Opnieuw proberen",
        CredentialsWords::Managed => "Beheerd",
        CredentialsWords::ManagedHint => {
            "Voor je beheerd met je aanmelding. Het kan hier niet worden ingetrokken."
        },
        CredentialsWords::Add => "Inloggegeven toevoegen",
        CredentialsWords::Kind => "Soort inloggegeven",
        CredentialsWords::TypeGit => "Git-token",
        CredentialsWords::TypeGitHint => {
            "Kloont een repository via HTTPS. Een persoonlijk toegangstoken met leesrechten (schrijven als de routine pusht)."
        },
        CredentialsWords::TypeMcp => "MCP-servertoken",
        CredentialsWords::TypeMcpHint => {
            "Laat een routine een MCP-server bereiken die een sleutel vraagt. Eén token, geen spaties."
        },
        CredentialsWords::TypeUrl => "MCP-serveradres",
        CredentialsWords::TypeUrlHint => {
            "Het volledige adres van een MCP-server met de sleutel in de URL. Eén https-URL, geen spaties."
        },
        CredentialsWords::TypeGeneric => "Ander geheim",
        CredentialsWords::TypeGenericHint => {
            "Elk ander geheim dat een routine nodig heeft, als omgevingsvariabele. Minstens 6 tekens."
        },
        CredentialsWords::Label => "Naam",
        CredentialsWords::LabelHint => {
            "Letters, cijfers, punten, streepjes en underscores; begint met een letter of cijfer; hoogstens 63 tekens. Routines gebruiken het inloggegeven onder deze naam."
        },
        CredentialsWords::Secret => "Geheime waarde",
        CredentialsWords::SecretHint => "Het wordt nooit meer getoond.",
        CredentialsWords::Save => "Inloggegeven opslaan",
        CredentialsWords::Saving => "Opslaan bezig",
        CredentialsWords::Close => "Sluiten",
        CredentialsWords::Revoke => "Intrekken",
        CredentialsWords::RevokeTitle => "{{name}} intrekken?",
        CredentialsWords::RevokeText => {
            "Routines die dit inloggegeven gebruiken mislukken tot je het opnieuw opslaat."
        },
        CredentialsWords::ReplaceTitle => "{{name}} bestaat al ({{type}}). De waarde vervangen?",
        CredentialsWords::ReplaceText => {
            "Routines die het gebruiken krijgen de nieuwe waarde vanaf hun volgende run."
        },
        CredentialsWords::Replace => "Vervangen",
        CredentialsWords::Keep => "Behouden",
        CredentialsWords::ExistsOther => {
            "{{name}} is al opgeslagen als {{type}}. Trek het eerst in, of kies een andere naam."
        },
        CredentialsWords::Expired => "Verlopen: sla het opnieuw op",
        CredentialsWords::Missing => "Ontbreekt: sla het opnieuw op",
        CredentialsWords::Renew => "Opnieuw opslaan",
        CredentialsWords::Grant => "Aan een routine geven",
        CredentialsWords::GrantTitle => "{{name}} aan een routine geven",
        CredentialsWords::GrantNone => "Geen routine om het aan te geven.",
        CredentialsWords::UsedBy => "Gebruikt door {{names}}",
        CredentialsWords::Unused => "Door geen routine gebruikt",
        CredentialsWords::Fault => "Niet opgeslagen: {{cause}}",
        CredentialsWords::NameEmpty => "Vul een naam in.",
        CredentialsWords::NameLong => "Hoogstens 63 tekens.",
        CredentialsWords::NameStart => "Begin met een letter of een cijfer.",
        CredentialsWords::NameChars => "Alleen letters, cijfers, punten, streepjes en underscores.",
        CredentialsWords::ValueEmpty => "Vul de geheime waarde in.",
        CredentialsWords::ValueLong => "Hoogstens 4096 tekens.",
        CredentialsWords::ValueSpaces => "Een MCP-token heeft geen spaties.",
        CredentialsWords::ValueUrl => "Een MCP-adres is één https-URL, zonder spaties.",
        CredentialsWords::ValueShort => "Minstens 6 tekens.",
        CredentialsWords::CmdAdd => "Een nieuw inloggegeven toevoegen",
        CredentialsWords::CmdCloseAdd => "Het nieuwe inloggegeven sluiten",
        CredentialsWords::CmdGit => "Er een Git-token van maken",
        CredentialsWords::CmdSave => "Het inloggegeven opslaan",
        CredentialsWords::CmdReplace => "De opgeslagen waarde vervangen",
        CredentialsWords::CmdRevoke => "Het geselecteerde inloggegeven intrekken",
        CredentialsWords::CmdConfirmRevoke => "Het intrekken bevestigen",
        CredentialsWords::CmdRenew => "Het geselecteerde inloggegeven opnieuw opslaan",
        CredentialsWords::CmdGrant => "Het geselecteerde inloggegeven aan een routine geven",
        CredentialsWords::CmdGrantTo => "Het aan de geselecteerde routine geven",
        CredentialsWords::CmdDismiss => "De vraag sluiten",
        CredentialsWords::CmdRetry => "De inloggegevens opnieuw lezen",
    }
}
