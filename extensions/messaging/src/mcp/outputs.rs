//! The argument and result shapes of the `messages` tools.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt_extension::mcp::McpOutputSchema;

use crate::directory::Member;
use crate::ids::ConversationId;
use crate::models::{ConversationSummary, ConversationView, MessageView, Person};

#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConversationsInput {
    #[schemars(description = "Return only conversations holding messages the caller has not read")]
    #[serde(default)]
    pub(crate) unread_only: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReadInput {
    #[schemars(description = "Conversation id, from messages_conversations")]
    pub(crate) conversation_id: ConversationId,
    #[schemars(description = "Messages per page, 1 to 200; 50 when omitted")]
    #[serde(default)]
    pub(crate) limit: Option<i64>,
    #[schemars(description = "Return only messages older than this seq; pass next_before_seq from the previous page")]
    #[serde(default)]
    pub(crate) before_seq: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PostInput {
    #[schemars(description = "Conversation id, from messages_conversations")]
    pub(crate) conversation_id: ConversationId,
    #[schemars(description = "Message text, 1 to 8000 characters; @username notifies that member of a channel")]
    pub(crate) body: String,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct MarkReadInput {
    #[schemars(description = "Conversation id, from messages_conversations")]
    pub(crate) conversation_id: ConversationId,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartInput {
    #[schemars(description = "The other people, each a user id, a username or an email address. Exactly one for a direct message; any number for a channel")]
    pub(crate) members: Vec<String>,
    #[schemars(description = "Give a name to create a channel: 1 to 40 lowercase letters, digits, '-' or '_'. Omit it for a direct message")]
    #[serde(default)]
    pub(crate) channel_name: Option<String>,
    #[schemars(description = "Optional first message to post once the conversation exists, 1 to 8000 characters")]
    #[serde(default)]
    pub(crate) message: Option<String>,
}

macro_rules! output {
    ($name:ident, $artifact:literal, { $($field:ident: $ty:ty),+ $(,)? }) => {
        #[derive(Debug, Clone, Serialize, JsonSchema)]
        pub(crate) struct $name {
            $(pub(crate) $field: $ty,)+
        }

        impl McpOutputSchema for $name {
            fn artifact_type() -> &'static str {
                $artifact
            }

            fn terse_wire(&self) -> bool {
                true
            }
        }
    };
}

output!(ConversationsOutput, "messages_conversations", {
    conversations: Vec<ConversationSummary>,
    unread_total: i64,
});
output!(HistoryOutput, "messages_history", {
    messages: Vec<MessageView>,
    authors: Vec<Person>,
    next_before_seq: Option<i64>,
});
output!(PostedOutput, "messages_message", { message: MessageView });
output!(MarkedOutput, "messages_read_state", {
    conversation_id: ConversationId,
    last_read_seq: i64,
});
output!(PeopleOutput, "messages_people", {
    members: Vec<Member>,
    next_cursor: Option<String>,
});
output!(StartedOutput, "messages_conversation", {
    conversation: ConversationView,
    message: Option<MessageView>,
});
