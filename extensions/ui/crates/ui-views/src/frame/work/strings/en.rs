//! The working pane's words in English.

use super::WorkWords;

#[must_use]
pub(super) const fn text(key: WorkWords) -> &'static str {
    match key {
        WorkWords::WorkPane => "Working pane",
        WorkWords::Back => "Back",
        WorkWords::Forward => "Forward",
        WorkWords::ClosePane => "Close the working pane",
        WorkWords::AskAbout => "Ask about this",
        WorkWords::OpenInPane => "Open in the working pane",
        WorkWords::Empty => {
            "Open a document, a fact, a decision or a change and it shows here beside the conversation."
        },
        WorkWords::EmptyTitle => "Nothing open here",
        WorkWords::WorkingOn => "Working on",
        WorkWords::ShowInPane => "Shows it in the working pane",
        WorkWords::BackToConversation => "Back to the conversation",
        WorkWords::ShowSidebar => "Show sidebar",
        WorkWords::HideSidebar => "Hide sidebar",
        WorkWords::ShowPane => "Show the working pane",
        WorkWords::HidePane => "Hide the working pane",
        WorkWords::ResizeSidebar => "Resize the sidebar",
        WorkWords::ResizePane => "Resize the working pane",
        WorkWords::CmdTogglePane => "Working pane visibility",
        WorkWords::CmdBack => "Back in the working pane",
        WorkWords::CmdForward => "Forward in the working pane",
        WorkWords::CmdClearBinding => "Stop working on the subject",
        WorkWords::Inbox => "Inbox",
        WorkWords::Drive => "Drive",
        WorkWords::Brain => "Brain",
        WorkWords::Governance => "Governance",
        WorkWords::Messages => "Messages",
        WorkWords::Members => "Members",
        WorkWords::SessionDetails => "Session details",
        WorkWords::Chat => "Chat",
        WorkWords::Proposals => "Proposed changes",
        WorkWords::Reload => "Reload",
        WorkWords::ChangedLines => "Changed lines",
        WorkWords::OpenNamed => "Open {{name}}",
        WorkWords::WorkingOnTitle => "Working on {{title}}",
        WorkWords::StopWorkingOn => "Stop working on {{title}}",
        WorkWords::ProposedOne => "{{count}} proposed change",
        WorkWords::ProposedOther => "{{count}} proposed changes",
        WorkWords::AuthorAgent => "{{name}} (agent), {{opened}}",
        WorkWords::Author => "{{name}}, {{opened}}",
        WorkWords::ChangeFrom => "Change proposed by {{name}}",
        WorkWords::Inserted => "Added: {{text}}",
        WorkWords::Deleted => "Removed: {{text}}",
        WorkWords::Unchanged => "Unchanged: {{text}}",
    }
}
