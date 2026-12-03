//! One handler per `messages` tool. The acting user is the verified caller of
//! the request context; each handler first requires that account to be
//! active, as the routes require a signed-in user, then calls the service.

use rmcp::ErrorData as McpError;
use systemprompt::identifiers::{McpExecutionId, UserId};
use systemprompt::models::RequestContext;
use systemprompt_extension::mcp::McpToolHandler;
use systemprompt_messaging_wire::{AuthorKind, ConversationClass, MemberRef, Visibility};

use super::MessageTools;
use super::outputs::{
    ConversationsInput, ConversationsOutput, HistoryOutput, MarkReadInput, MarkedOutput, PostInput,
    PostedOutput, ReadInput, StartInput, StartedOutput,
};
use crate::MessagingError;
use crate::models::{CreateConversation, DEFAULT_PAGE, HistoryQuery, MAX_PAGE, PostMessage, checked_body};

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
    "The caller's direct messages and channels, and the agent-only conversations they can read, each with its id, class (group, direct, agent or agent_only), members (people and agents), an excerpt of the newest message and the caller's unread count. Use it first to find a conversation id; set unread_only to see only what is waiting.",
    ConversationsInput => ConversationsOutput, |svc, input, ctx| {
        let conversations = svc
            .list_summaries(ctx.user_id(), input.unread_only.unwrap_or(false))
            .await?;
        let unread_total: i64 = conversations.iter().map(|entry| entry.conversation.unread).sum();
        let agent_conversations = conversations
            .iter()
            .filter(|entry| {
                matches!(
                    entry.conversation.class,
                    ConversationClass::Agent | ConversationClass::AgentOnly
                )
            })
            .count();
        let summary = format!(
            "{} conversations ({agent_conversations} with agents), {unread_total} unread",
            conversations.len()
        );
        Ok((ConversationsOutput { conversations, unread_total }, summary))
    });

messages_tool!(Read, "messages_read", true,
    "Messages of one conversation the caller belongs to or can read (a public channel or an agent-only conversation), newest first, with their authors; author_kind tells a person from an agent or a system line. Pages of limit (default 50, at most 200); pass the returned next_before_seq as before_seq for older messages. A deleted message has an empty body and a deleted_at time. Does not mark anything read.",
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
        let mut author_ids: Vec<UserId> = messages
            .iter()
            .filter(|message| message.author_kind == AuthorKind::User)
            .map(|message| UserId::new(message.author_id.as_str()))
            .collect();
        author_ids.sort();
        author_ids.dedup();
        let authors = svc.list_people(&author_ids).await?;
        let summary = format!("{} messages", messages.len());
        Ok((HistoryOutput { messages, authors, next_before_seq }, summary))
    });

messages_tool!(Post, "messages_post", false,
    "Post a text message to a conversation as the caller, who must be a member. The other person in a direct message, or each @username mentioned in a channel, is notified and open apps update at once. Text only: attachments are added in the app.",
    PostInput => PostedOutput, |svc, input, ctx| {
        let post = PostMessage {
            body: input.body,
            attachments: Vec::new(),
            card: None,
        };
        let message = svc
            .post(ctx.user_id(), ctx.auth_token(), &input.conversation_id, &post)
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
    "Start a conversation as the caller. One member (a person in members, or an agent in agents) and no channel_name opens the direct message with them, returning the existing one if there is one; a channel_name creates a channel with the caller and the named people and agents. A channel naming only agents is an agent-only conversation: public, read by people without joining, and the caller reads it rather than belongs to it. People are user ids, usernames or email addresses of active users; agents are agent names. The optional message is posted as the caller (as the opening message of a new channel).",
    StartInput => StartedOutput, |svc, input, ctx| {
        let first = input.message.as_deref().map(checked_body).transpose()?;
        let people = svc.resolve_members(&input.members).await?;
        let mut members: Vec<MemberRef> = people.into_iter().map(MemberRef::User).collect();
        members.extend(input.agents.into_iter().map(MemberRef::Agent));
        let Some(name) = input.channel_name else {
            let mut members = members.into_iter();
            let (Some(with), None) = (members.next(), members.next()) else {
                return Err(MessagingError::Invalid(
                    "name exactly one person or agent for a direct message, or give channel_name to create a channel",
                )
                .into());
            };
            let created = svc.create(ctx.user_id(), CreateConversation::Dm { with }).await?;
            let Some(body) = first else {
                let summary = format!("conversation {}", created.id);
                return Ok((StartedOutput { conversation: created, message: None }, summary));
            };
            let post = PostMessage {
                body,
                attachments: Vec::new(),
                card: None,
            };
            let message = svc
                .post(ctx.user_id(), ctx.auth_token(), &created.id, &post)
                .await?;
            let conversation = svc.conversation(ctx.user_id(), &created.id).await?;
            let summary = format!("conversation {} with a first message", conversation.id);
            return Ok((StartedOutput { conversation, message: Some(message) }, summary));
        };
        let opened = first.is_some();
        let request = CreateConversation::Channel {
            name,
            visibility: Visibility::Private,
            members,
            opening: first,
        };
        let conversation = svc.create(ctx.user_id(), request).await?;
        let message = if opened {
            let newest = HistoryQuery {
                before_seq: None,
                after_seq: None,
                limit: Some(1),
            };
            svc.history(ctx.user_id(), &conversation.id, newest).await?.messages.pop()
        } else {
            None
        };
        let summary = format!("conversation {}", conversation.id);
        Ok((StartedOutput { conversation, message }, summary))
    });
