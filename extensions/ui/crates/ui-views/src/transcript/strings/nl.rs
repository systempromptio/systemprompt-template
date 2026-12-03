//! The transcript's words in Dutch.

use super::TranscriptWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: TranscriptWords) -> &'static str {
    match key {
        TranscriptWords::Transcript => "Gesprek",
        TranscriptWords::Loading => "Het gesprek wordt geladen",
        TranscriptWords::You => "Jij",
        TranscriptWords::Assistant => "Assistent",
        TranscriptWords::Copy => "Kopiëren",
        TranscriptWords::Copied => "Gekopieerd",
        TranscriptWords::RevertToHere => "Hierheen terugzetten",
        TranscriptWords::ShowMore => "Meer tonen",
        TranscriptWords::ShowLess => "Minder tonen",
        TranscriptWords::MessageActions => "Berichtacties",
        TranscriptWords::Reasoning => "Redenering",
        TranscriptWords::ReasoningLive => "Redeneert nu",
        TranscriptWords::ReasoningFor => "Redeneert nu · {{seconds}} s",
        TranscriptWords::Working | TranscriptWords::Running => "Bezig",
        TranscriptWords::ShowDetails => "Details tonen: {{what}}",
        TranscriptWords::HideDetails => "Details verbergen: {{what}}",
        TranscriptWords::Input => "Invoer",
        TranscriptWords::Output => "Uitvoer",
        TranscriptWords::Changes => "Wijzigingen",
        TranscriptWords::NewBelow => "Nieuwe berichten hieronder",
        TranscriptWords::NewBelowMany => "{{count}} nieuwe berichten hieronder",
        TranscriptWords::JumpToEnd | TranscriptWords::PaletteJump => "Naar het laatste bericht",
        TranscriptWords::LoadEarlier => "Eerdere berichten laden (nog {{count}})",
        TranscriptWords::Retry | TranscriptWords::RetryLoad => "Opnieuw proberen",
        TranscriptWords::Approval => "Goedkeuringsverzoek",
        TranscriptWords::AskedBy => "van {{agent}}",
        TranscriptWords::Compacted => "Eerdere beurten zijn samengevat om ruimte te besparen",
        TranscriptWords::Unavailable => "Gesprek niet beschikbaar",
        TranscriptWords::OfflineTitle => "Offline",
        TranscriptWords::Offline => "Nieuwe berichten komen binnen zodra de verbinding terug is.",
        TranscriptWords::FactRule => "Tegengehouden door",
        TranscriptWords::FactGrant => "Goedkeuren staat toe",
        TranscriptWords::GrantOnce => "Deze aanroep, één keer",
        TranscriptWords::FactLapses => "Verloopt",
        TranscriptWords::LapsesNow => "Nu",
        TranscriptWords::LapsesMinutes => "Over {{minutes}} min",
        TranscriptWords::LapsesHours => "Over {{hours}} u {{minutes}} min",
        TranscriptWords::TimedOut => {
            "Verlopen voordat iemand antwoordde; de aanroep is niet uitgevoerd"
        },
        TranscriptWords::WaitingDecision => "Wacht op jouw beslissing",
        TranscriptWords::GoToRequest => "Ga naar het verzoek op de plek van het berichtvenster",
        TranscriptWords::NotFound => "De instantie heeft dit verzoek niet meer",
        TranscriptWords::RuleHeld => "Regel: {{rule}}",
        TranscriptWords::Waiting => "Wachtend",
        TranscriptWords::Done => "Klaar",
        TranscriptWords::FailedTool => "Tool mislukt",
        TranscriptWords::RuleTitle => "Geblokkeerd door een regel",
        TranscriptWords::DeniedByYou => "Je hebt dit geweigerd",
        TranscriptWords::Stopped => "Gestopt",
        TranscriptWords::NextRule => {
            "Wijzig de regel in Instellingen, Machtigingen, of probeer het anders."
        },
        TranscriptWords::NextRejected => {
            "Zeg in je volgende bericht wat er in plaats daarvan moet gebeuren."
        },
        TranscriptWords::NextTool => "De assistent ziet dit en kan het opnieuw proberen.",
        TranscriptWords::NextLoad => "Controleer de verbinding en probeer het opnieuw.",
        TranscriptWords::NextApproval => "Keur het opnieuw goed of af.",
        TranscriptWords::NextStream => {
            "Wat binnenkwam blijft bewaard. Probeer opnieuw om het te volgen."
        },
        TranscriptWords::NextRefused => {
            "Vraag een beheerder om toegang, of open een ander gesprek."
        },
        TranscriptWords::Paused => {
            "Gepauzeerd terwijl de app op de achtergrond staat. Hij haalt bij als je terugkomt."
        },
        TranscriptWords::RefusedOpen => "De instantie weigerde dit gesprek te openen",
        TranscriptWords::Reconnecting => "Verbinding verbroken. Opnieuw verbinden",
        TranscriptWords::ReconnectingAttempt => {
            "Verbinding verbroken. Opnieuw verbinden, poging {{attempt}}"
        },
        TranscriptWords::SentAt => "Verstuurd {{ago}}, {{at}}",
        TranscriptWords::AtUtc => "{{date}}, {{time}} UTC",
        TranscriptWords::ApprovedOnce => "Eenmalig goedgekeurd",
        TranscriptWords::ApprovedSession => "Goedgekeurd voor deze sessie",
        TranscriptWords::AlwaysAllowed => "Altijd toegestaan",
        TranscriptWords::Denied => "Geweigerd",
        TranscriptWords::DeniedBecause => "Geweigerd: {{reason}}",
        TranscriptWords::DecidedByYou => "{{decision}} door jou",
        TranscriptWords::DecidedElsewhere => "{{decision}} op een ander apparaat",
        TranscriptWords::DecidedByOther => "{{decision}} door {{who}} op een ander apparaat",
        TranscriptWords::Today => "Vandaag",
        TranscriptWords::Yesterday => "Gisteren",
        TranscriptWords::DaysAgo => "{{count}} dagen geleden",
        TranscriptWords::LastWeek => "Vorige week",
        TranscriptWords::WeeksAgo => "{{count}} weken geleden",
        TranscriptWords::JustNow => "zojuist",
        TranscriptWords::MinAgo => "{{count}} min geleden",
        TranscriptWords::HoursAgo => "{{count}} u geleden",
        TranscriptWords::DaysShort => "{{count}} d geleden",
        TranscriptWords::ExitCode => "Exitcode {{code}}",
        TranscriptWords::WillRead => "De assistent gaat dit bestand lezen.",
        TranscriptWords::WillReadMany => "De assistent gaat deze bestanden lezen.",
        TranscriptWords::WillChange => "De assistent gaat dit bestand wijzigen.",
        TranscriptWords::WillChangeMany => "De assistent gaat deze bestanden wijzigen.",
        TranscriptWords::WillRun => "De assistent gaat deze opdracht uitvoeren.",
        TranscriptWords::WillFetch => "De assistent gaat dit adres ophalen.",
        TranscriptWords::WillOutside => "De assistent gaat buiten het project werken, in deze map.",
        TranscriptWords::WillUse => {
            "De assistent gaat {{permission}} gebruiken op wat hieronder staat."
        },
        TranscriptWords::TokenOne => "{{count}} token",
        TranscriptWords::TokenOther => "{{count}} tokens",
        TranscriptWords::UsageFirst => "eerste token na {{time}}",
        TranscriptWords::UsageIn => "{{count}} in",
        TranscriptWords::UsageInCached => "{{count}} in ({{cached}} uit cache)",
        TranscriptWords::UsageOut => "{{count}} uit",
        TranscriptWords::PaletteFocusHeld => "Naar het wachtende verzoek",
        TranscriptWords::PaletteEarlier => "Eerdere berichten laden",
        TranscriptWords::PaletteReload => "Het gesprek opnieuw laden",
        TranscriptWords::PaletteCopy => "Het geselecteerde bericht kopiëren",
        TranscriptWords::PaletteRevert => "Terugzetten naar het geselecteerde bericht",
        TranscriptWords::PaletteOpenReference => "Het genoemde gesprek openen",
    }
}
