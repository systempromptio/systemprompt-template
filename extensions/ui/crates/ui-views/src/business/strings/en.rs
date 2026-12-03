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
    }
}
