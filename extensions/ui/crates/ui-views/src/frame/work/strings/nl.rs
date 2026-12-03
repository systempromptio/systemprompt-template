//! The working pane's words in Dutch.

use super::WorkWords;

#[must_use]
pub(super) const fn text(key: WorkWords) -> &'static str {
    match key {
        WorkWords::WorkPane => "Werkpaneel",
        WorkWords::Back => "Terug",
        WorkWords::Forward => "Vooruit",
        WorkWords::ClosePane => "Het werkpaneel sluiten",
        WorkWords::AskAbout => "Hierover vragen",
        WorkWords::OpenInPane => "In het werkpaneel openen",
        WorkWords::Empty => {
            "Open een document, een feit, een besluit of een wijziging en het verschijnt hier naast het gesprek."
        },
        WorkWords::EmptyTitle => "Hier is niets geopend",
        WorkWords::WorkingOn => "Bezig met",
        WorkWords::ShowInPane => "Toont het in het werkpaneel",
        WorkWords::BackToConversation => "Terug naar het gesprek",
        WorkWords::ShowSidebar => "Zijbalk tonen",
        WorkWords::HideSidebar => "Zijbalk verbergen",
        WorkWords::ShowPane => "Het werkpaneel tonen",
        WorkWords::HidePane => "Het werkpaneel verbergen",
        WorkWords::ResizeSidebar => "Het formaat van de zijbalk wijzigen",
        WorkWords::ResizePane => "Het formaat van het werkpaneel wijzigen",
        WorkWords::CmdTogglePane => "Zichtbaarheid van het werkpaneel",
        WorkWords::CmdBack => "Terug in het werkpaneel",
        WorkWords::CmdForward => "Vooruit in het werkpaneel",
        WorkWords::CmdClearBinding => "Stoppen met werken aan het onderwerp",
        WorkWords::Inbox => "Inbox",
        WorkWords::Drive => "Drive",
        WorkWords::Brain => "Brain",
        WorkWords::Governance => "Governance",
        WorkWords::Messages => "Berichten",
        WorkWords::Members => "Leden",
        WorkWords::SessionDetails => "Sessiedetails",
        WorkWords::Chat => "Chat",
        WorkWords::Proposals => "Voorgestelde wijzigingen",
        WorkWords::Reload => "Opnieuw laden",
        WorkWords::ChangedLines => "Gewijzigde regels",
        WorkWords::OpenNamed => "{{name}} openen",
        WorkWords::WorkingOnTitle => "Bezig met {{title}}",
        WorkWords::StopWorkingOn => "Stoppen met werken aan {{title}}",
        WorkWords::ProposedOne => "{{count}} voorgestelde wijziging",
        WorkWords::ProposedOther => "{{count}} voorgestelde wijzigingen",
        WorkWords::AuthorAgent => "{{name}} (agent), {{opened}}",
        WorkWords::Author => "{{name}}, {{opened}}",
        WorkWords::ChangeFrom => "Wijziging voorgesteld door {{name}}",
        WorkWords::Inserted => "Toegevoegd: {{text}}",
        WorkWords::Deleted => "Verwijderd: {{text}}",
        WorkWords::Unchanged => "Ongewijzigd: {{text}}",
    }
}
