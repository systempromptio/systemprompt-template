//! The Brain's words in Dutch.

use super::BrainWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: BrainWords) -> &'static str {
    match key {
        BrainWords::Brain => "Brain",
        BrainWords::Facts => "Feiten",
        BrainWords::Loading => "De Brain wordt geladen",
        BrainWords::Search => "Feiten zoeken",
        BrainWords::SearchHint => "Zoeken",
        BrainWords::Filters => "Filters",
        BrainWords::LoadMore => "Meer feiten laden",
        BrainWords::MoreToLoad => "Er zijn meer feiten te laden",
        BrainWords::FactDescription => "{{status}}, {{meta}}",
        BrainWords::PinnedDescription => "Vastgezet, {{status}}, {{meta}}",
        BrainWords::Retry => "Opnieuw proberen",
        BrainWords::NextLoad => "Controleer de verbinding en probeer het opnieuw.",
        BrainWords::Empty => {
            "Nog geen feiten; geaccepteerde geheugenvoorstellen komen hier terecht."
        },
        BrainWords::NoMatches => "Geen overeenkomende feiten.",
        BrainWords::Unavailable => "Brain niet beschikbaar",
        BrainWords::OfflineTitle => "Offline",
        BrainWords::Offline => "Feiten verschijnen zodra de verbinding terug is",
        BrainWords::Saved => "De feiten zoals bewaard {{when}}",
        BrainWords::DeniedTitle => "Brain geblokkeerd door beleid",
        BrainWords::Denied => "Je account mag de Brain op deze instantie niet lezen",
        BrainWords::NextDenied => "Vraag een beheerder om toegang.",
        BrainWords::AskAccess => "Toegang vragen",
        BrainWords::InvalidSearch => {
            "Die zoekopdracht is geen filter dat de Brain aanneemt: {{cause}}"
        },
        BrainWords::WithheldTitle => "Brain hier niet beschikbaar",
        BrainWords::Withheld => "Deze instantie laat de Brain voor deze app niet toe.",
        BrainWords::NextWithheld => {
            "Vraag een beheerder om de Brain-extensie voor deze app op de instantie toe te laten."
        },
        BrainWords::DetachedTitle => "Geen instantie verbonden",
        BrainWords::Detached => {
            "De Brain verschijnt zodra deze app met een instantie is verbonden."
        },
        BrainWords::NextDetached => "Meld je aan bij een instantie via Instellingen, Account.",
        BrainWords::DisabledTitle => "Brain uitgeschakeld",
        BrainWords::Disabled => {
            "Deze instantie meldt dat haar Brain is uitgeschakeld, dus er zijn geen feiten of voorstellen om te tonen."
        },
        BrainWords::NextDisabled => {
            "Vraag een beheerder om brain.enabled op true te zetten in het profiel van de instantie en de instantie opnieuw te starten."
        },
        BrainWords::Fact => "Feit",
        BrainWords::FactLoading => "Het feit wordt geladen",
        BrainWords::CloseFact => "Het feit sluiten",
        BrainWords::Source => "Bron",
        BrainWords::Recorded => "Vastgelegd",
        BrainWords::Fields => "Velden",
        BrainWords::Timeline => "Tijdlijn",
        BrainWords::NoTimeline => "Geen revisies vastgelegd.",
        BrainWords::TimelineLabel => "{{change}}, {{by}}, {{when}}",
        BrainWords::Proposals => "Geheugenvoorstellen",
        BrainWords::Accept => "Accepteren",
        BrainWords::Reject => "Afwijzen",
        BrainWords::Accepting => "Wordt onthouden",
        BrainWords::Rejecting => "Wordt afgewezen",
        BrainWords::Approved => "Voorstel geaccepteerd; de Brain onthoudt het nu.",
        BrainWords::Rejected => "Voorstel afgewezen; er is niets onthouden.",
        BrainWords::RefusedTitle => "Beslissing geweigerd",
        BrainWords::NextRefused => "Het voorstel staat weer in de wachtrij; beslis opnieuw.",
        BrainWords::PendingOne => "{{count}} voorstel wacht",
        BrainWords::PendingOther => "{{count}} voorstellen wachten",
        BrainWords::From => "Van {{source}}, {{ago}}",
        BrainWords::FactMeta => "{{kind}}, {{source}}, {{when}}",
        BrainWords::Named => "{{what}}: {{name}}",
        BrainWords::FailNoInstance => "Er is geen instantie met de Brain verbonden",
        BrainWords::FailUnconfirmed => "De instantie heeft haar Brain nog niet bevestigd",
        BrainWords::FailDisabled => "De Brain is uitgeschakeld op deze instantie",
        BrainWords::FailNotFound => "Dat feit of voorstel is niet meer zichtbaar voor je",
        BrainWords::FailForbidden => "Je account mag dat niet doen op deze instantie",
        BrainWords::FailTombstoned => "Dat feit is gewist en kan niet opnieuw worden vastgelegd",
        BrainWords::FailConflict => "Dat voorstel is intussen gewijzigd",
        BrainWords::FailInvalid => "De instantie heeft dat verzoek niet geaccepteerd",
        BrainWords::FailSignedOut => "Je aanmelding is verlopen",
        BrainWords::FailRateLimited => "De instantie is bezet",
        BrainWords::FailUnreachable => "De instantie kon niet worden bereikt",
        BrainWords::FailUnexpected => {
            "De instantie antwoordde op een manier die deze app niet begrijpt"
        },
        BrainWords::NextSignedOut => "Meld je opnieuw aan en probeer het daarna opnieuw.",
        BrainWords::NextRefresh => "Vernieuw de lijst.",
        BrainWords::NextConflict => "Vernieuw en beslis daarna opnieuw.",
        BrainWords::NextTurnOn => "Vraag een beheerder om het in te schakelen.",
        BrainWords::NextInvalid => "Probeer het op een andere manier of vraag het een beheerder.",
        BrainWords::NextMoment => "Probeer het zo meteen opnieuw.",
        BrainWords::Entered => "Handmatig ingevoerd",
        BrainWords::FromSession => "Uit een sessie",
        BrainWords::FromDocument => "Uit een document",
        BrainWords::FromComment => "Uit een opmerking",
        BrainWords::FromRun => "Uit een agentrun",
        BrainWords::AcrossSessions => "Gezien in meerdere sessies",
        BrainWords::FromSystem => "Van {{system}}",
        BrainWords::CmdToggleFilter => "Dit filter aan- of uitzetten",
        BrainWords::CmdClearFilters => "De Brain-filters wissen",
        BrainWords::CmdReload => "De Brain opnieuw laden",
        BrainWords::CmdOpenInstance => "De instellingen van de instantie openen",
        BrainWords::CmdAsk => "Toegang tot de Brain vragen",
        BrainWords::OpenFact => "Het feit openen",
        BrainWords::Confirm => "Bevestigen",
        BrainWords::Confirming => "Wordt bevestigd",
        BrainWords::Remove => "Verwijderen",
        BrainWords::Removing => "Wordt verwijderd",
        BrainWords::RemoveAsk => {
            "Dit feit uit de Brain verwijderen? Het wordt niet meer opgehaald."
        },
        BrainWords::Keep => "Behouden",
        BrainWords::Pin => "Vastmaken",
        BrainWords::Unpin => "Losmaken",
        BrainWords::ChangeRefusedTitle => "Wijziging geweigerd",
        BrainWords::NextChangeRefused => "Het feit is ongewijzigd; probeer het opnieuw.",
        BrainWords::View => "Weergave",
        BrainWords::Cards => "Kaarten",
        BrainWords::Graph => "Graaf",
        BrainWords::GraphLabel => "Kennisgraaf",
        BrainWords::GraphHint => {
            "Feiten staan rond hun onderwerp; lijnen verbinden ze met hun thema's en een stippellijn verbindt feiten uit dezelfde bron."
        },
        BrainWords::CmdConfirm => "Dit feit bevestigen",
        BrainWords::CmdPin => "Dit feit vastmaken of losmaken",
        BrainWords::CmdRemove => "Dit feit verwijderen",
        BrainWords::CmdRemoveYes => "Het feit dat erom vraagt verwijderen",
        BrainWords::CmdKeep => "Het feit behouden",
        BrainWords::CmdShowCards => "De Brain als kaarten tonen",
        BrainWords::CmdShowGraph => "De Brain als graaf tonen",
        BrainWords::CmdClearGraph => "De selectie in de graaf wissen",
    }
}
