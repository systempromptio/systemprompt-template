//! The settings page's words in Dutch.

use super::Words;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: Words) -> &'static str {
    match key {
        Words::Settings => "Instellingen",
        Words::Sections => "Onderdelen van de instellingen",
        Words::Back => "Terug naar instellingen",
        Words::Saving => "Bezig met opslaan",
        Words::RolledBack => "Wijziging niet opgeslagen",
        Words::NextSave => {
            "De vorige waarde is terug. Probeer de wijziging opnieuw of vraag het een beheerder."
        },
        Words::Retry => "Opnieuw proberen",
        Words::Unavailable => "Instellingen niet beschikbaar",
        Words::Address => "Adres",
        Words::User => "Aangemeld als",
        Words::Organisation => "Organisatie",
        Words::Switch => "Andere instantie kiezen",
        Words::SignOut => "Afmelden",
        Words::ActingTitle => "Namens jou handelen in de Drive",
        Words::ActingBadgeOn => "Aan",
        Words::ActingRenewing => "Je sessie wordt vernieuwd",
        Words::ActingRenew => "Nu vernieuwen",
        Words::ActingCancel => "Annuleren",
        Words::ActingOn => {
            "De app kan tot {{time}} als {{person}} handelen in de Drive. De sessie vernieuwt zichzelf op de achtergrond."
        },
        Words::ActingSoon => {
            "De app kan tot {{time}} als {{person}} handelen in de Drive. Vernieuw nu, zodat je dan niet hoeft te stoppen."
        },
        Words::Fact => "{{name}}: {{value}}",
        Words::DefaultModel => "Standaardmodel",
        Words::NoModels => {
            "De instantie biedt dit account geen modellen aan; een beheerder kan er een toelaten."
        },
        Words::ModelLabel => "{{name}}, {{provider}}",
        Words::Rules => "Regels",
        Words::NoRules => "Nog geen regels; elke toolaanroep vraagt eerst.",
        Words::Remove => "Regel verwijderen",
        Words::AddTitle => "Nieuwe regel",
        Words::Permission => "Machtiging",
        Words::PermissionHint => "Een tool, zoals bash, edit of webfetch",
        Words::Pattern => "Patroon",
        Words::PatternHint => {
            "Waarop de regel van toepassing is, zoals git * of * voor elke aanroep"
        },
        Words::Action => "Actie",
        Words::Add => "Regel toevoegen",
        Words::PermissionEmpty => "Noem de tool waarvoor de regel geldt, zoals bash of edit.",
        Words::PermissionSpaces => {
            "Een machtiging is één woord; haal de spaties weg, zoals in webfetch."
        },
        Words::PatternEmpty => "Geef aan wat de regel dekt, of schrijf * voor elke aanroep.",
        Words::Duplicate => {
            "Er bestaat al een regel voor {{permission}} {{pattern}}; wijzig in plaats daarvan de actie in de lijst."
        },
        Words::RuleLabel => "{{action}}: {{scope}}, {{source}}",
        Words::Servers => "MCP-servers",
        Words::NoServers => "Er zijn geen MCP-servers ingesteld voor dit project.",
        Words::DefaultAgent => "Standaardagent",
        Words::Subagents => "Subagenten",
        Words::NoAgents => "Er zijn geen agents beschikbaar in dit project.",
        Words::Skills => "Vaardigheden",
        Words::NoSkills => "Er zijn geen vaardigheden geïnstalleerd.",
        Words::NoDescription => "Geen beschrijving",
        Words::SourceInstance => "Instantie",
        Words::SourceProject => "Project",
        Words::SourceBuiltIn => "Ingebouwd",
        Words::Connecting => "Verbinden",
        Words::ConnectedOne => "Verbonden, {{count}} tool",
        Words::ConnectedOther => "Verbonden, {{count}} tools",
        Words::CouldNotStart => "Kon niet starten",
        Words::NeedsSignIn => "Aanmelding nodig",
        Words::TurnedOff => "Uitgeschakeld",
        Words::ServerFailed => "{{state}}: {{cause}}",
        Words::Listed => "{{name}}, {{source}}, {{what}}",
        Words::Push => "Pushmeldingen",
        Words::PushAbout => "Goedkeuringen die op je wachten, antwoorden en runs die klaar zijn",
        Words::NoPush => "Dit apparaat ontvangt geen meldingen van de app.",
        Words::Search => "Sneltoetsen zoeken",
        Words::SearchHint => "Filter op actie of toets",
        Words::NoMatch => "Geen sneltoets gevonden.",
        Words::ShortcutLabel => "{{action}}: {{keys}}",
        Words::Version => "Versie",
        Words::Build => "Build",
        Words::Core => "Kern",
        Words::Copy => "Diagnose kopiëren",
        Words::CmdSignOut => "Afmelden bij deze instantie",
        Words::CmdModel => "Het geselecteerde model als standaard instellen",
        Words::CmdAgent => "De geselecteerde agent als standaard instellen",
        Words::CmdAction => "De actie van de nieuwe regel kiezen",
        Words::CmdAdd => "De machtigingsregel toevoegen",
        Words::CmdRemove => "De geselecteerde regel verwijderen",
        Words::CmdTheme => "Het kleurenschema wijzigen",
        Words::CmdBrand => "Het merk wijzigen",
        Words::CmdRetry => "Instellingen opnieuw laden",
        Words::CmdBack => "Terug naar de lijst met instellingen",
        Words::CmdOpen => "Instellingen openen",
        Words::ManagedPolicy => {
            "Ingesteld door het beleid van de instantie, dus hier niet te verwijderen"
        },
        Words::ManagedProject => {
            "Ingesteld in het instellingenbestand van het project; wijzig hem daar"
        },
        Words::ManagedUser => "Als lijst in je instellingenbestand geschreven; wijzig hem daar",
        Words::ManagedDefault => "Ingebouwd, dus niet te verwijderen",
        Words::GroupWindow => "Venster",
        Words::GroupConversation => "Gesprek",
        Words::GroupComposer => "Invoerveld",
        Words::GroupBrain => "Brain",
        Words::GroupDrive => "Drive",
        Words::GroupGovernance => "Governance",
        Words::GroupInbox => "Inbox",
        Words::GroupSignIn => "Aanmelden",
        Words::GroupApprovals => "Goedkeuringen",
        Words::GroupAgents => "Agents",
        Words::GroupStartRun => "Een run starten",
        Words::GroupCancelRun => "Een run annuleren",
        Words::GroupSchedules => "Planningen",
        Words::GroupArtifact => "Artefact",
    }
}
