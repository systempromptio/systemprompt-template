//! One handler per `messages` tool. The acting user is the verified caller of
//! the request context; each handler first requires that account to be
//! active, as the routes require a signed-in user, then calls the service.

use rmcp::ErrorData as McpError;
use systemprompt::identifiers::{McpExecutionId, UserId};
use systemprompt::models::RequestContext;
use systemprompt::models::auth::caller_actor;
use systemprompt_extension::mcp::McpToolHandler;

use super::MessageTools;
use super::outputs::{
    ConversationsInput, ConversationsOutput, HistoryOutput, MarkReadInput, MarkedOutput,
    PeopleOutput, PostInput, PostedOutput, ReadInput, StartInput, StartedOutput,
};
use crate::MessagingError;
use crate::authorship::agent_posted_by;
use crate::directory::PeopleQuery;
use crate::service::Author;
use crate::models::{CreateConversation, DEFAULT_PAGE, HistoryQuery, MAX_PAGE, PostMessage, checked_body};

fn agent_author(ctx: &RequestContext) -> Author<'_> {
    Author {
        user: ctx.user_id(),
        posted_by: agent_posted_by(&caller_actor(ctx)),
        bearer: ctx.auth_token(),
    }
}

macro_rules! messages_tool {
    (
        $handler:ident, $name:literal, $read_only:literal, $desc:literal,
        $input:ty => $output:ty,
        |$svc:ident, $arg:ident, $ctx:ident| $body:block
    ) => {
        #[derive(Debug, Clone, Copy)]
        pub(crate) struct $handler<'a> {
            pub(crate) tools: &'a MessageTools,
        }

        impl McpToolHandler for $handler<'_> {
            type Input = $input;
            type Output = $output;

            fn tool_name(&self) -> &'static str {
                $name
            }

            fn description(&self) -> &'static str {
                $desc
            }

            fn read_only(&self) -> bool {
                $read_only
            }

            async fn handle(
                &self,
                $arg: $input,
                $ctx: &RequestContext,
                _exec_id: &McpExecutionId,
            ) -> Result<($output, String), McpError> {
                let $svc = self.tools.service();
                $svc.require_caller($ctx.user_id()).await?;
                $body
            }
        }
    };
}

messages_tool!(Conversations, "messages_conversations", true,
    "The caller's direct messages and channels, each with its id, members (id, username, display name), an excerpt of the newest message and the caller's unread count. Use it first to find a conversation id; set unread_only to see only what is waiting.",
    ConversationsInput => ConversationsOutput, |svc, input, ctx| {
        let conversations = svc
            .list_summaries(ctx.user_id(), input.unread_only.unwrap_or(false))
            .await?;
        let unread_total: i64 = conversations.iter().map(|entry| entry.conversation.unread).sum();
        let summary = format!("{} conversations, {unread_total} unread", conversations.len());
        Ok((ConversationsOutput { conversations, unread_total }, summary))
    });

messages_tool!(Read, "messages_read", true,
    "Messages of one conversation the caller belongs to, newest first, with their authors. Pages of limit (default 50, at most 200); pass the returned next_before_seq as before_seq for older messages. A deleted message has an empty body and a deleted_at time. Does not mark anything read.",
    ReadInput => HistoryOutput, |svc, input, ctx| {
        let limit = input.limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
        let query = HistoryQuery {
            before_seq: input.before_seq,
            after_seq: None,
            limit: Some(limit),
        };
        let mut messages = svc
            .history(ctx.user_id(), &input.conversation_id, query)
            .await?
            .messages;
        messages.reverse();
        let full = i64::try_from(messages.len()).is_ok_and(|count| count >= limit);
        let next_before_seq = messages
            .last()
            .map(|oldest| oldest.seq)
            .filter(|seq| full && *seq > 1);
        let mut author_ids: Vec<UserId> = messages.iter().map(|message| message.author_id.clone()).collect();
        author_ids.sort();
        author_ids.dedup();
        let authors = svc.list_people(&author_ids).await?;
        let summary = format!("{} messages", messages.len());
        Ok((HistoryOutput { messages, authors, next_before_seq }, summary))
    });

messages_tool!(Post, "messages_post", false,
    "Post a text message to a conversation for the caller, who must be a member. It is shown as written by an agent on the caller's behalf. The other person in a direct message, or each @username mentioned in a channel, is notified and open apps update at once. Text only: attachments are added in the app.",
    PostInput => PostedOutput, |svc, input, ctx| {
        let post = PostMessage {
            body: input.body,
            attachments: Vec::new(),
        };
        let message = svc
            .post(agent_author(ctx), &input.conversation_id, &post)
            .await?;
        let summary = format!("posted message {} to {}", message.seq, input.conversation_id);
        Ok((PostedOutput { message }, summary))
    });

messages_tool!(MarkRead, "messages_mark_read", false,
    "Mark a conversation read for the caller up to its newest message, clearing its unread count. Use it after the caller has seen the messages, not merely because you read them.",
    MarkReadInput => MarkedOutput, |svc, input, ctx| {
        let state = svc.mark_all_read(ctx.user_id(), &input.conversation_id).await?;
        let summary = format!("{} read up to {}", input.conversation_id, state.last_read_seq);
        Ok((
            MarkedOutput {
                conversation_id: input.conversation_id,
                last_read_seq: state.last_read_seq,
            },
            summary,
        ))
    });

messages_tool!(Start, "messages_start", false,
    "Start a conversation as the caller and optionally post a first message. One member and no channel_name opens the direct message with that person, returning the existing one if there is one; a channel_name creates a channel with the caller and the named members. Members are user ids, usernames or email addresses of active users.",
    StartInput => StartedOutput, |svc, input, ctx| {
        let first = input.message.as_deref().map(checked_body).transpose()?;
        let mut members = svc.resolve_members(&input.members).await?.into_iter();
        let request = match input.channel_name {
            Some(name) => CreateConversation::Channel {
                name,
                members: members.collect(),
            },
            None => match (members.next(), members.next()) {
                (Some(with), None) => CreateConversation::Dm { with },
                _ => {
                    return Err(MessagingError::Invalid(
                        "name exactly one member for a direct message, or give channel_name to create a channel",
                    )
                    .into());
                },
            },
        };
        let created = svc.create(ctx.user_id(), request).await?;
        let Some(body) = first else {
            let summary = format!("conversation {}", created.id);
            return Ok((StartedOutput { conversation: created, message: None }, summary));
        };
        let post = PostMessage {
            body,
            attachments: Vec::new(),
        };
        let message = svc
            .post(agent_author(ctx), &created.id, &post)
            .await?;
        let conversation = svc.conversation(ctx.user_id(), &created.id).await?;
        let summary = format!("conversation {} with a first message", conversation.id);
        Ok((StartedOutput { conversation, message: Some(message) }, summary))
    });

messages_tool!(People, "messages_people", true,
    "Every member of this instance the caller may message: id, username, display name, kind (person or anonymous) and the id of the caller's direct message with them when one exists. Service accounts are never listed. Filter with query; pass next_cursor as cursor for the next page. Use it to find whom to message before messages_start.",
    PeopleQuery => PeopleOutput, |svc, query, ctx| {
        let page = svc.people(ctx.user_id(), &query).await?;
        let summary = format!("{} members", page.members.len());
        Ok((PeopleOutput { members: page.members, next_cursor: page.next_cursor }, summary))
    });
