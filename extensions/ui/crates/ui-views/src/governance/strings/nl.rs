//! The governance views' words in Dutch.

use super::GovernanceWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: GovernanceWords) -> &'static str {
    match key {
        GovernanceWords::Line => "Governance",
        GovernanceWords::Summary => {
            "De regels die voor deze sessie gelden en elke beslissing die ze namen."
        },
        GovernanceWords::Detail => "Governance voor deze sessie",
        GovernanceWords::Rules => "Regels voor deze sessie",
        GovernanceWords::Decisions => "Recente beslissingen",
        GovernanceWords::NoRules => "Geen eigen regels; de standaard van de instantie geldt.",
        GovernanceWords::NoDecisions => "Nog geen beslissingen.",
        GovernanceWords::AskAccess => "Toegang aanvragen",
        GovernanceWords::Loading => "Laden",
        GovernanceWords::Retry => "Opnieuw proberen",
        GovernanceWords::Unavailable => "Governance niet beschikbaar",
        GovernanceWords::NextLoad => "Controleer de verbinding en probeer het opnieuw.",
        GovernanceWords::RefusedTitle => "Geblokkeerd door beleid",
        GovernanceWords::NextAsk => {
            "Vraag toegang aan en een beheerder ziet de regel en het bereik."
        },
        GovernanceWords::Covering => "Deze geldt voor {{scope}}.",
        GovernanceWords::Instance => "Instantie",
        GovernanceWords::Stale => "Laatst bijgewerkt: {{when}}. {{cause}}",
        GovernanceWords::AgoNow => "zojuist",
        GovernanceWords::AgoMinutes => "{{count}} min geleden",
        GovernanceWords::AgoHours => "{{count}} u geleden",
        GovernanceWords::AgoYesterday => "gisteren",
        GovernanceWords::AgoDays => "{{count}} dagen geleden",
        GovernanceWords::FailUnreachable => "de instantie is onbereikbaar",
        GovernanceWords::FailRateLimited => "de instantie vroeg om het rustiger aan te doen",
        GovernanceWords::FailRefused => "de instantie weigerde de aanmelding",
        GovernanceWords::FailKeyChanged => "de ondertekeningssleutel van de instantie is gewijzigd",
        GovernanceWords::FailBadSignature => "de handtekening van het beleid klopt niet",
        GovernanceWords::FailStale => "het beleid is ouder dan het toegepaste beleid",
        GovernanceWords::FailInvalid => "het beleid kon niet worden gelezen",
        GovernanceWords::FailInsecure => "de verbinding is niet veilig",
        GovernanceWords::FailService => "de instantie had een probleem",
        GovernanceWords::FailHostWithheld => "de instantie biedt de desktop-app niet aan",
        GovernanceWords::FailNotEnabled => "de desktop-app is niet ingeschakeld voor dit account",
        GovernanceWords::SignedOut => "Afgemeld",
        GovernanceWords::Inactive => "Niet actief",
        GovernanceWords::NoSync => "Synchronisatie uit",
        GovernanceWords::Waiting => "Wacht op synchronisatie",
        GovernanceWords::Syncing => "Synchroniseren",
        GovernanceWords::Synced => "Gesynchroniseerd {{when}}",
        GovernanceWords::SyncFailed => "Synchronisatie mislukt {{when}}",
        GovernanceWords::SourceInstance => "Beleid van de instantie",
        GovernanceWords::SourceOrganisation => "Beleid van de organisatie",
        GovernanceWords::SourceUser => "Je instellingen",
        GovernanceWords::SourceProject => "Projectinstellingen",
        GovernanceWords::SourceDefault => "Standaard",
        GovernanceWords::Allow => "Toestaan",
        GovernanceWords::Ask => "Vragen",
        GovernanceWords::Deny => "Weigeren",
        GovernanceWords::ScopeBare => "{{permission}}-aanroepen",
        GovernanceWords::ScopeEvery => "elke {{permission}}-aanroep",
        GovernanceWords::ScopeMatching => {
            "{{permission}}-aanroepen die overeenkomen met {{pattern}}"
        },
        GovernanceWords::RuleLabel => "{{action}}: {{scope}}, volgens {{source}}",
        GovernanceWords::Allowed => "Toegestaan",
        GovernanceWords::Asked => "Gevraagd",
        GovernanceWords::Denied => "Geweigerd",
        GovernanceWords::PhraseInstance => "het beleid van de instantie",
        GovernanceWords::PhraseOrganisation => "het beleid van de organisatie",
        GovernanceWords::PhraseUser => "je instellingen",
        GovernanceWords::PhraseProject => "de projectinstellingen",
        GovernanceWords::PhraseDefault => "het standaardbeleid",
        GovernanceWords::Denial => "Een regel in {{source}} blokkeert {{scope}}.",
        GovernanceWords::LastAllowed => "toegestaan",
        GovernanceWords::LastAsked => "eerst gevraagd",
        GovernanceWords::LastDenied => "geweigerd",
        GovernanceWords::LastDecision => "{{tool}} {{verb}}, {{when}}",
        GovernanceWords::FixSyncNow => "Nu synchroniseren",
        GovernanceWords::FixSignIn => "Opnieuw aanmelden",
        GovernanceWords::FixReviewKey => "Sleutel controleren",
        GovernanceWords::FixAskAdministrator => "Een beheerder vragen",
        GovernanceWords::NotAdmittedHarness => {
            "Deze instantie biedt deze app niet aan; een beheerder kan dat inschakelen."
        },
        GovernanceWords::NotAdmittedExtension => {
            "Deze instantie heeft geen governance-extensie; een beheerder kan die inschakelen."
        },
        GovernanceWords::CmdFix => "Het synchronisatieprobleem oplossen",
        GovernanceWords::CmdInstance => "De instantie tonen",
        GovernanceWords::CmdAsk => "Toegang aanvragen voor de geselecteerde beslissing",
        GovernanceWords::CmdRule => "De geselecteerde regel openen",
        GovernanceWords::CmdRules => "Toestemmingsregels openen",
        GovernanceWords::CmdDecision => "De geselecteerde beslissing openen",
        GovernanceWords::CmdThisDecision => "Deze beslissing openen",
        GovernanceWords::CmdRetry => "Governance opnieuw laden",
        GovernanceWords::Search => "Beslissingen zoeken",
        GovernanceWords::SearchHint => "Een tool, een pad of een regel",
        GovernanceWords::Filters => "Tonen",
        GovernanceWords::FilterAll => "Alle",
        GovernanceWords::FilterSession => "Deze sessie",
        GovernanceWords::ColOutcome => "Uitkomst",
        GovernanceWords::ColCall => "Aanroep",
        GovernanceWords::ColRule => "Regel",
        GovernanceWords::ColWhen => "Wanneer",
        GovernanceWords::NoMatches => "Geen beslissingen komen overeen.",
        GovernanceWords::CmdClearSearch => "Zoekopdracht voor beslissingen wissen",
        GovernanceWords::CmdShowAll => "Alle beslissingen tonen",
        GovernanceWords::CmdShowAllowed => "Toegestane beslissingen tonen",
        GovernanceWords::CmdShowDenied => "Geweigerde beslissingen tonen",
        GovernanceWords::CmdShowSession => "Beslissingen van deze sessie tonen",
        GovernanceWords::RulesDefault => "De standaard van de instantie geldt",
        GovernanceWords::NoDecisionsLine => {
            "Elke toolaanroep van de agent wordt gecontroleerd en hier getoond."
        },
        GovernanceWords::DecisionsEmpty => "Nog geen beslissingen",
        GovernanceWords::SetBy => "Ingesteld door",
        GovernanceWords::Reason => "Waarom",
    }
}
