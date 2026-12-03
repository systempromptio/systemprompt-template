//! The grouped Settings pages' words in Dutch.

use super::PageWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: PageWords) -> &'static str {
    match key {
        PageWords::SignedInAs => "Aangemeld als",
        PageWords::SignedIn => "Aangemeld",
        PageWords::Organisation => "Organisatie",
        PageWords::GroupInstance | PageWords::OnInstance => "Instantie",
        PageWords::Name => "Naam",
        PageWords::Address => "Adres",
        PageWords::Sync => "Synchronisatie",
        PageWords::Synced | PageWords::UpToDate => "Bijgewerkt",
        PageWords::Syncing => "Synchroniseren",
        PageWords::SyncWaiting => "Wacht op synchronisatie",
        PageWords::SyncOffline => "Offline",
        PageWords::SyncSignedOut => "Afgemeld",
        PageWords::SwitchInstance => "Andere instantie kiezen",
        PageWords::SignOut | PageWords::SigningOut => "Afmelden",
        PageWords::SignOutNote => {
            "Afmelden verwijdert de aanmelding van {{device}}. Je sessies blijven op de instantie."
        },
        PageWords::DefaultModel => "Standaardmodel",
        PageWords::DefaultModelNote => "Een nieuwe sessie begint met dit model.",
        PageWords::NoModelsOffered => {
            "De instantie biedt dit account geen modellen aan; een beheerder kan er een toelaten."
        },
        PageWords::Agents => "Agents",
        PageWords::AgentsNote => {
            "De agent waarmee een nieuwe chat begint. Elke agent werkt onder het beleid van de instantie."
        },
        PageWords::NoAgentsOffered => "De instantie biedt dit account geen agents aan.",
        PageWords::Servers => "Servers",
        PageWords::ServersNote => {
            "MCP-servers draaien op de instantie of op een computer. Ze staan op {{device}}, dat ze niet kan starten of stoppen."
        },
        PageWords::NoServersOffered => "De instantie levert geen MCP-servers.",
        PageWords::OnDevice => "Dit apparaat",
        PageWords::Connecting => "Verbinden",
        PageWords::ToolOne => "Verbonden, {{count}} tool",
        PageWords::ToolOther => "Verbonden, {{count}} tools",
        PageWords::CouldNotStart => "Kon niet starten: {{cause}}",
        PageWords::NeedsSignIn => "Aanmelding vereist",
        PageWords::TurnedOff => "Uitgeschakeld",
        PageWords::Policy => "Beleid",
        PageWords::SetBy => "Ingesteld door",
        PageWords::Rules => "Regels",
        PageWords::PolicyNote => {
            "Het beleid waaronder {{device}} werkt, wordt op de instantie ingesteld en geldt voor elke toolaanroep."
        },
        PageWords::ApprovalHeader => "Als geen regel van toepassing is",
        PageWords::ApprovalAsk => "Eerst vragen",
        PageWords::ApprovalAllow => "Toestaan",
        PageWords::ApprovalDeny => "Weigeren",
        PageWords::ApprovalNote => "Een aanroep die eerst vraagt, wacht op je in Goedkeuringen.",
        PageWords::Scheme => "Kleurenschema",
        PageWords::SchemeNote => "Systeem volgt de weergave die voor {{device}} is ingesteld.",
        PageWords::System => "Systeem",
        PageWords::Light => "Licht",
        PageWords::Dark => "Donker",
        PageWords::TextSize => "Lettergrootte",
        PageWords::SizeSmall => "Klein",
        PageWords::SizeDefault => "Standaard",
        PageWords::SizeLarge => "Groot",
        PageWords::SizeLarger => "Groter",
        PageWords::SizeLargest => "Grootst",
        PageWords::Motion => "Beweging",
        PageWords::MotionReduced => "Beperkt",
        PageWords::MotionFull => "Volledig",
        PageWords::MotionNote => {
            "Beperkt houdt animaties tot een minimum; Systeem volgt de instelling van {{device}}."
        },
        PageWords::Language => "Taal",
        PageWords::ColourTheme => "Kleurthema",
        PageWords::Permission => "Toestemming",
        PageWords::Allowed => "Toegestaan",
        PageWords::NotAllowed => "Niet toegestaan",
        PageWords::NotAsked => "Nog niet gevraagd",
        PageWords::NotKnown => "Nog niet bekend",
        PageWords::AllowPush => "Meldingen toestaan",
        PageWords::OpenSystemSettings => "Systeeminstellingen openen",
        PageWords::DeniedNote => {
            "Meldingen van de app staan uit in de systeeminstellingen van {{device}}."
        },
        PageWords::PermissionNote => "Het systeem bepaalt of de app op {{device}} mag melden.",
        PageWords::Push => "Pushmeldingen",
        PageWords::PushNote => {
            "Goedkeuringen die op je wachten, antwoorden en runs die klaar zijn, bereiken {{device}} als de app niet op de voorgrond staat."
        },
        PageWords::Categories => "Wat binnenkomt",
        PageWords::CatApprovals => "Goedkeuringen",
        PageWords::CatReplies => "Antwoorden",
        PageWords::CatRuns => "Runs",
        PageWords::CatMentions => "Vermeldingen",
        PageWords::On => "Aan",
        PageWords::Off => "Uit",
        PageWords::Version => "Versie",
        PageWords::Build => "Build",
        PageWords::Core => "Kern",
        PageWords::Status => "Status",
        PageWords::UpdateAvailable => "Update beschikbaar",
        PageWords::UpdateRequired => "Update vereist",
        PageWords::MinimumNote => {
            "De instantie vereist versie {{version}} of nieuwer op {{device}}."
        },
        PageWords::OpenStore => "De winkel openen",
        PageWords::UpdatesNote => "Nieuwe versies bereiken {{device}} via de appwinkel.",
        PageWords::CopyDiagnostics => "Diagnose kopiëren",
        PageWords::Copied => "Gekopieerd",
        PageWords::CopyNote => {
            "De versie, build, kern en het adres van de instantie, voor een supportverzoek. Er wordt geen inloggegeven gekopieerd."
        },
        PageWords::Licences => "Opensourcelicenties",
        PageWords::Instances => "Instanties",
        PageWords::AddInstance => "Instantie toevoegen",
        PageWords::AddressLabel => "Adres van de instantie",
        PageWords::AddressHint => "acme.example",
        PageWords::Continue => "Doorgaan",
        PageWords::Cancel => "Annuleren",
        PageWords::SignOutAsk => "Afmelden bij {{instance}}?",
        PageWords::SignOutBody => {
            "De aanmelding wordt van {{device}} verwijderd. Meld je opnieuw aan om de instantie te gebruiken."
        },
        PageWords::Loading => "Laden",
        PageWords::Retry => "Opnieuw proberen",
        PageWords::Checked => "{{name}}, gekozen",
        PageWords::Fact => "{{name}}: {{value}}",
        PageWords::ApprovalUnknown => {
            "De instantie vertelt {{device}} niet wat er gebeurt als geen regel van toepassing is."
        },
    }
}
