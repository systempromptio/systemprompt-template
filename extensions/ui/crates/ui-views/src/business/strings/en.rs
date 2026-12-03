//! The Messages destination's words in English.

use super::BizWords;

#[must_use]
pub(super) const fn text(key: BizWords) -> &'static str {
    match key {
        BizWords::Retry => "Try again",
        BizWords::Refresh => "Refresh",
        BizWords::Loading => "Loading",
        BizWords::ReadFailed => "{{what}} could not be read.",
        BizWords::ActionFailed => "That was not saved. {{cause}}",
        BizWords::Messages => "Messages",
        BizWords::Send => "Send",
        BizWords::Conversations => "Conversations",
        BizWords::NoConversations => "No conversations yet.",
        BizWords::NoMessages => "No messages in this conversation yet.",
        BizWords::ComposerLabel => "Message",
        BizWords::Sending => "Sending",
        BizWords::AttachOpen => "Attach the open document",
        BizWords::RemoveAttachment => "Remove {{name}}",
        BizWords::Unread => "{{count}} unread",
        BizWords::Edited => "edited",
        BizWords::MessageDeleted => "Message deleted",
        BizWords::You => "You",
        BizWords::Attachment => "Document {{name}}",
        BizWords::BackToConversations => "Back to conversations",
        BizWords::CmdOpen => "Open the first conversation",
        BizWords::CmdRemoveAttachment => "Remove the first attachment",
        BizWords::AgentBadge => "Agent",
        BizWords::ModeH2h => "Person to person",
        BizWords::ModeA2h => "Agent and person",
        BizWords::ModeA2a => "Agent to agent",
        BizWords::WrittenBy => "Written by {{agent}} for {{person}}",
        BizWords::MachineNote => {
            "Both sides of this conversation are agents. You can read it and step in with the message box below."
        },
        BizWords::MachineEarlier => "Show {{count}} earlier lines",
        BizWords::MachineFewer => "Show fewer lines",
        BizWords::CmdToggleEarlier => "Show or hide the earlier agent lines",
        BizWords::Members => "Members",
        BizWords::Search => "Search",
        BizWords::SearchMembers => "Search members",
        BizWords::MemberPerson => "Person",
        BizWords::MemberGuest => "Guest",
        BizWords::MessageAction => "Message",
        BizWords::MessageNamed => "Message {{name}}",
        BizWords::MembersDenied => "Your account cannot see the members of this instance.",
        BizWords::MembersOffline => {
            "The instance cannot be reached. Members show here when it is back."
        },
        BizWords::NoMembers => "No members match.",
        BizWords::SelectedCount => "{{count}} selected",
        BizWords::StartGroup => "Start a group",
        BizWords::GroupNeedsMore => "Choose at least two members for a group.",
        BizWords::ClearSelection => "Clear the selection",
        BizWords::LoadMore => "Load more",
        BizWords::Opening => "Opening",
        BizWords::GroupName => "Group name",
        BizWords::BadGroupName => {
            "A group name is 1 to 40 lowercase letters, digits, hyphens or underscores."
        },
        BizWords::CmdMessageFirst => "Message the first member",
        BizWords::CmdToggleFirst => "Select the first member",
    }
}
