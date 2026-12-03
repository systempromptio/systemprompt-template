//! The `messages` MCP toolset: the caller's conversations, one conversation's
//! history, posting, marking read, starting a conversation and the members
//! directory. Every tool acts
//! as the signed-in caller through [`MessagingService`], so membership,
//! validation, notifications and realtime delivery are those of the HTTP API.
//! There is deliberately no edit, delete, attachment or membership tool: a
//! person does those in the app.

mod outputs;
mod tools;

use std::sync::Arc;

use systemprompt::identifiers::McpServerId;
use systemprompt::mcp::host::ToolsetBuildResult;
use systemprompt::system::HostContext;

use crate::service::MessagingService;
use tools::{Conversations, MarkRead, People, Post, Read, Start};

pub(crate) const TOOLSET_ID: &str = "messages";

const INSTRUCTIONS: &str = "Team messaging for the signed-in person: direct messages and channels. You see only conversations they belong to and you post for them, shown as an agent writing on their behalf, so write what they asked you to say. Start with messages_conversations to find a conversation and its id (unread_only narrows it to what is waiting), read it with messages_read (newest first; pass next_before_seq as before_seq for older messages), reply with messages_post and clear the unread count with messages_mark_read once they have seen the messages. messages_start opens a direct message with one person or creates a channel with several; people are named by user id, username or email address; messages_people lists everyone they can message and any direct message they already have with each. Mention someone in a channel as @username to notify them. You cannot edit or delete messages, attach documents, or add and remove channel members here; a person does those in the app.";

#[derive(Debug)]
pub(crate) struct MessageTools {
    service: Arc<MessagingService>,
    server: McpServerId,
}

impl MessageTools {
    pub(crate) fn service(&self) -> &MessagingService {
        &self.service
    }
}

systemprompt_member_kit::member_toolset!(MessageTools, id: TOOLSET_ID, instructions: INSTRUCTIONS, label: "messages", {
    "messages_conversations" => Conversations,
    "messages_read" => Read,
    "messages_post" => Post,
    "messages_mark_read" => MarkRead,
    "messages_start" => Start,
    "messages_people" => People,
});

pub(crate) fn build(host: &HostContext, server: &McpServerId) -> ToolsetBuildResult {
    let service = Arc::clone(host.state().get::<Arc<MessagingService>>()?);
    Ok(Some(Box::new(MessageTools {
        service,
        server: server.clone(),
    })))
}
