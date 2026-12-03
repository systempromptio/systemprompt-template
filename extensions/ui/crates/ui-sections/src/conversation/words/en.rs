//! What the Conversation section says in English.

use super::ConversationSay;

#[must_use]
pub(super) const fn text(key: ConversationSay) -> &'static str {
    match key {
        ConversationSay::WithheldHere => "{{what}} is not available on this device.",
        ConversationSay::CanRename => "Renaming a conversation",
        ConversationSay::CanArchive => "Archiving a conversation",
        ConversationSay::CanDelete => "Deleting a conversation",
        ConversationSay::CanStop => "Stopping a reply",
        ConversationSay::CanCopy => "Copying a message",
        ConversationSay::CanArtifacts => "Opening what an agent made",
        ConversationSay::CanMentions => "Mentioning a document or a person",
        ConversationSay::CanAttachments => "Attaching a file",
        ConversationSay::CanModels => "Choosing a model",
        ConversationSay::CanEffort => "Choosing the effort",
        ConversationSay::CanCommands => "Slash commands",
        ConversationSay::CanQuestions => "Answering an agent's question",
        ConversationSay::CanReviews => "Reviewing an agent's changes",
        ConversationSay::CanRetry => "Asking for the reply again",
        ConversationSay::CanEditResend => "Editing a sent message",
        ConversationSay::CanRevert => "Going back to an earlier message",
        ConversationSay::Unreachable => "The instance cannot be reached.",
        ConversationSay::Gone => "This conversation is gone.",
        ConversationSay::NoAgent => "No agent is available to talk to.",
    }
}
