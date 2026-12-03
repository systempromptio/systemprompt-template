//! The Messages destination's words in Dutch.

use super::BizWords;

#[must_use]
pub(super) const fn text(key: BizWords) -> &'static str {
    match key {
        BizWords::Retry => "Opnieuw proberen",
        BizWords::Refresh => "Vernieuwen",
        BizWords::Loading => "Laden",
        BizWords::ReadFailed => "{{what}} kon niet worden gelezen.",
        BizWords::ActionFailed => "Dat is niet opgeslagen. {{cause}}",
        BizWords::Messages => "Berichten",
        BizWords::Send => "Versturen",
        BizWords::Conversations => "Gesprekken",
        BizWords::NoConversations => "Nog geen gesprekken.",
        BizWords::NoMessages => "Nog geen berichten in dit gesprek.",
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
        BizWords::CmdOpen => "Eerste gesprek openen",
        BizWords::CmdRemoveAttachment => "Eerste bijlage verwijderen",
        BizWords::AgentBadge => "Agent",
        BizWords::ModeH2h => "Persoon tot persoon",
        BizWords::ModeA2h => "Agent en persoon",
        BizWords::ModeA2a => "Agent tot agent",
        BizWords::WrittenBy => "Geschreven door {{agent}} voor {{person}}",
        BizWords::MachineNote => {
            "Beide kanten van dit gesprek zijn agents. Je kunt het lezen en ingrijpen met het berichtvak."
        },
        BizWords::MachineEarlier => "{{count}} eerdere regels tonen",
        BizWords::MachineFewer => "Minder regels tonen",
        BizWords::CmdToggleEarlier => "De eerdere regels van de agents tonen of verbergen",
        BizWords::Members => "Leden",
        BizWords::Search => "Zoeken",
        BizWords::SearchMembers => "Leden zoeken",
        BizWords::MemberPerson => "Persoon",
        BizWords::MemberGuest => "Gast",
        BizWords::MessageAction => "Bericht",
        BizWords::MessageNamed => "Bericht aan {{name}}",
        BizWords::MembersDenied => "Je account kan de leden van deze instantie niet zien.",
        BizWords::MembersOffline => {
            "De instantie is niet bereikbaar. Leden verschijnen hier zodra ze terug is."
        },
        BizWords::NoMembers => "Geen leden gevonden.",
        BizWords::SelectedCount => "{{count}} geselecteerd",
        BizWords::StartGroup => "Een groep starten",
        BizWords::GroupNeedsMore => "Kies minstens twee leden voor een groep.",
        BizWords::ClearSelection => "De selectie wissen",
        BizWords::LoadMore => "Meer laden",
        BizWords::Opening => "Openen",
        BizWords::GroupName => "Groepsnaam",
        BizWords::BadGroupName => {
            "Een groepsnaam heeft 1 tot 40 kleine letters, cijfers, streepjes of underscores."
        },
        BizWords::CmdMessageFirst => "Bericht aan het eerste lid",
        BizWords::CmdToggleFirst => "Het eerste lid selecteren",
    }
}
