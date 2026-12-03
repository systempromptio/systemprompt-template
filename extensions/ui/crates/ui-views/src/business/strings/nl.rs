//! The Messages destination's words in Dutch.

use super::BizWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: BizWords) -> &'static str {
    match key {
        BizWords::Retry => "Opnieuw proberen",
        BizWords::Refresh => "Vernieuwen",
        BizWords::ReadFailed => "{{what}} kon niet worden gelezen.",
        BizWords::ActionFailed => "Dat is niet opgeslagen. {{cause}}",
        BizWords::Messages => "Berichten",
        BizWords::Send => "Versturen",
        BizWords::Conversations => "Gesprekken",
        BizWords::NoMessages => "Nog geen berichten in dit gesprek.",
        BizWords::PickConversation => "Kies een gesprek.",
        BizWords::ComposerLabel => "Bericht",
        BizWords::Sending => "Bezig met versturen",
        BizWords::AttachOpen => "Open document bijvoegen",
        BizWords::RemoveAttachment => "{{name}} verwijderen",
        BizWords::Unread => "{{count}} ongelezen",
        BizWords::Edited => "bewerkt",
        BizWords::MessageDeleted => "Bericht verwijderd",
        BizWords::You => "Jij",
        BizWords::Attachment => "Document {{name}}",
        BizWords::BackToConversations => "Terug naar gesprekken",
        BizWords::GroupsSection => "Groepen",
        BizWords::DirectSection => "Directe berichten",
        BizWords::AgentsSection => "Agents",
        BizWords::AgentConversationsSection => "Gesprekken tussen agents",
        BizWords::PeopleSection => "Personen",
        BizWords::NewGroup => "Nieuwe groep",
        BizWords::BrowseGroups => "Groepen bekijken",
        BizWords::Join => "Deelnemen",
        BizWords::Joined => "Lid",
        BizWords::Leave => "Verlaten",
        BizWords::AddMember => "Lid toevoegen",
        BizWords::Public => "Openbaar",
        BizWords::Private => "Privé",
        BizWords::AgentOnly => "Alleen agents",
        BizWords::AgentBadge => "Agent",
        BizWords::GroupName => "Groepsnaam",
        BizWords::Invite => "Personen en agents uitnodigen",
        BizWords::Create => "Aanmaken",
        BizWords::Cancel => "Annuleren",
        BizWords::SearchPeople => "Personen en agents zoeken",
        BizWords::NoGroups => "Nog geen groepen.",
        BizWords::NoDirect => "Nog geen directe berichten.",
        BizWords::NoAgents => "Nog geen gesprekken met agents.",
        BizWords::NoAgentConversations => "Nog geen gesprekken tussen agents.",
        BizWords::NoPeople => "Niemand gevonden.",
        BizWords::NoPublicGroups => "Geen openbare groepen om lid van te worden.",
        BizWords::ReaderNotice => "Je leest dit gesprek. Word lid om te schrijven.",
        BizWords::Continue => "Doorgaan",
        BizWords::TurnsLeft => "Nog {{count}} beurten",
        BizWords::MemberCount => "{{count}} leden",
        BizWords::AgentThinking => "{{name}} denkt na",
        BizWords::SystemAgentUnavailable => "De agent kon niet antwoorden. Probeer het zo opnieuw.",
        BizWords::SystemTurnBudgetSpent => {
            "De agents hebben hun beurten gebruikt. Druk op Doorgaan om ze verder te laten gaan."
        },
        BizWords::ShareTo => "Delen in {{name}}",
        BizWords::CardSession => "Sessie",
        BizWords::CardDocument => "Document",
        BizWords::CardApproval => "Goedkeuring",
        BizWords::CloseThread => "Gesprek sluiten",
        BizWords::CloseBrowse => "Groepenlijst sluiten",
        BizWords::StartDirectMessage => "Bericht aan de gekozen persoon of agent",
        BizWords::OpenSharedItem => "Gedeeld item openen",
        BizWords::OpenGroupReference => "Genoemde groep openen",
        BizWords::BadGroupName => {
            "Een groepsnaam heeft 1 tot 40 kleine letters, cijfers, streepjes of underscores."
        },
        BizWords::AgentOnlyNeedsAgent => {
            "Een gesprek met alleen agents heeft minstens één agent nodig."
        },
        BizWords::OpeningMessage => "Openingsbericht",
        BizWords::OpeningHint => "De agents beginnen bij dit bericht.",
        BizWords::Members => "Leden",
        BizWords::SearchMembers => "Leden zoeken",
        BizWords::MessageAction => "Bericht",
        BizWords::MessageNamed => "Bericht aan {{name}}",
        BizWords::MembersDenied => "Je account kan de leden van deze instantie niet zien.",
        BizWords::MembersOffline => {
            "De instantie is niet bereikbaar. Leden verschijnen hier zodra ze terug is."
        },
        BizWords::NoMembers => "Geen leden gevonden.",
        BizWords::SelectedCount => "{{count}} geselecteerd",
        BizWords::StartGroup => "Een groep starten",
        BizWords::ClearSelection => "De selectie wissen",
        BizWords::Opening => "Openen",
        BizWords::CmdMessageFirst => "Bericht aan het eerste lid",
        BizWords::CmdToggleFirst => "Het eerste lid selecteren",
    }
}
