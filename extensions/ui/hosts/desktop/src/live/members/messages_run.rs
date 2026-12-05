//! The Messages destination's calls to the messaging member.

use systemprompt_messaging_wire::paths::{
    BASE, BEFORE_SEQ, CHANNELS, CONVERSATION, CONVERSATIONS, DIRECTORY, JOIN, LIMIT, MEMBER,
    MEMBERS, MESSAGES, READ, TURNS, UNREAD,
};
use systemprompt_messaging_wire::{
    AddMember, ChannelList, ConversationId, ConversationList, ConversationView, Directory,
    MarkRead, MemberRef, MessagePage, MessageView, PostMessage, RefillTurns, UnreadCounts,
};

use super::client::{Call, MembersClient};
use super::error::MembersError;
use super::messages::{MessagesEffect, MessagesEvent};

const PAGE: &str = "100";

#[must_use]
pub fn segment(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[must_use]
pub fn at(path: &str, conversation: &ConversationId) -> String {
    format!(
        "{BASE}{}",
        path.replace("{id}", &segment(conversation.as_str()))
    )
}

async fn list(client: &MembersClient) -> Result<(Vec<ConversationView>, u64), MembersError> {
    let list: ConversationList = client
        .get(Call::get(
            "GET /api/messaging/conversations",
            format!("{BASE}{CONVERSATIONS}"),
        ))
        .await?;
    let unread: UnreadCounts = client
        .get(Call::get(
            "GET /api/messaging/unread",
            format!("{BASE}{UNREAD}"),
        ))
        .await?;
    Ok((list.conversations, u64::try_from(unread.total).unwrap_or(0)))
}

async fn history(
    client: &MembersClient,
    conversation: &ConversationId,
    before: Option<i64>,
) -> Result<Vec<MessageView>, MembersError> {
    let mut call = Call::get(
        "GET /api/messaging/conversations/{id}/messages",
        at(MESSAGES, conversation),
    )
    .with(LIMIT, PAGE);
    if let Some(before) = before {
        call = call.with(BEFORE_SEQ, before.to_string());
    }
    client
        .get::<MessagePage>(call)
        .await
        .map(|page| page.messages)
}

async fn done(
    client: &MembersClient,
    call: Call,
    body: Option<&(impl serde::Serialize + Sync)>,
) -> Result<(), MembersError> {
    client.send(call, body).await.map(|_| ())
}

async fn conversation(client: &MembersClient, conversation: ConversationId) -> MessagesEvent {
    let call = Call::get(
        "GET /api/messaging/conversations/{id}",
        at(CONVERSATION, &conversation),
    );
    let result = client.get::<ConversationView>(call).await;
    MessagesEvent::Conversation {
        id: conversation,
        result,
    }
}

async fn mark_read(
    client: &MembersClient,
    conversation: &ConversationId,
    seq: i64,
) -> MessagesEvent {
    let call = Call::post(
        "POST /api/messaging/conversations/{id}/read",
        at(READ, conversation),
    );
    MessagesEvent::Marked(done(client, call, Some(&MarkRead { seq })).await)
}

async fn join(client: &MembersClient, conversation: ConversationId) -> MessagesEvent {
    let call = Call::post(
        "POST /api/messaging/conversations/{id}/join",
        at(JOIN, &conversation),
    );
    let result = done(client, call, None::<&()>).await;
    MessagesEvent::Joined {
        id: conversation,
        result,
    }
}

async fn leave(client: &MembersClient, conversation: ConversationId, user: &str) -> MessagesEvent {
    let call = Call::delete(
        "DELETE /api/messaging/conversations/{id}/members/{user_id}",
        at(MEMBER, &conversation).replace("{user_id}", &segment(user)),
    );
    let result = done(client, call, None::<&()>).await;
    MessagesEvent::Left {
        id: conversation,
        result,
    }
}

async fn add_member(
    client: &MembersClient,
    conversation: ConversationId,
    member: MemberRef,
) -> MessagesEvent {
    let call = Call::post(
        "POST /api/messaging/conversations/{id}/members",
        at(MEMBERS, &conversation),
    );
    let result = done(client, call, Some(&AddMember { member })).await;
    MessagesEvent::MemberAdded {
        id: conversation,
        result,
    }
}

async fn refill(client: &MembersClient, conversation: ConversationId) -> MessagesEvent {
    let call = Call::post(
        "POST /api/messaging/conversations/{id}/turns",
        at(TURNS, &conversation),
    );
    let result = done(client, call, Some(&RefillTurns { turns: None })).await;
    MessagesEvent::Refilled {
        id: conversation,
        result,
    }
}

pub async fn run(client: &MembersClient, effect: MessagesEffect) -> MessagesEvent {
    match effect {
        MessagesEffect::List => MessagesEvent::Listed(list(client).await),
        MessagesEffect::Directory => {
            let call = Call::get("GET /api/messaging/directory", format!("{BASE}{DIRECTORY}"));
            MessagesEvent::Directory(client.get::<Directory>(call).await)
        },
        MessagesEffect::Thread(id) => {
            let result = history(client, &id, None).await;
            MessagesEvent::Thread { id, result }
        },
        MessagesEffect::Conversation(id) => conversation(client, id).await,
        MessagesEffect::Window(id) => {
            let result = history(client, &id, None).await;
            MessagesEvent::Window { id, result }
        },
        MessagesEffect::Earlier { id, before } => {
            let result = history(client, &id, Some(before)).await;
            MessagesEvent::Earlier { id, result }
        },
        MessagesEffect::Send {
            id: conversation,
            body,
            attachments,
            card,
        } => {
            #[expect(
                clippy::literal_string_with_formatting_args,
                reason = "the route template names its path parameter; it is a call label, not a format string"
            )]
            let call = Call::post(
                "POST /api/messaging/conversations/{id}/messages",
                at(MESSAGES, &conversation),
            );
            let post = PostMessage {
                body,
                attachments: attachments.iter().map(ToString::to_string).collect(),
                card,
            };
            let result = client.json(call, Some(&post)).await;
            MessagesEvent::Sent {
                id: conversation,
                result,
            }
        },
        MessagesEffect::MarkRead { id, seq } => mark_read(client, &id, seq).await,
        MessagesEffect::Create(create) => {
            let call = Call::post(
                "POST /api/messaging/conversations",
                format!("{BASE}{CONVERSATIONS}"),
            );
            MessagesEvent::Created(client.json(call, Some(&create)).await)
        },
        MessagesEffect::Join(id) => join(client, id).await,
        MessagesEffect::Leave { id, user } => leave(client, id, user.as_str()).await,
        MessagesEffect::AddMember { id, member } => add_member(client, id, member).await,
        MessagesEffect::Browse => {
            let call = Call::get("GET /api/messaging/channels", format!("{BASE}{CHANNELS}"));
            let result = client
                .get::<ChannelList>(call)
                .await
                .map(|list| list.channels);
            MessagesEvent::Browsed(result)
        },
        MessagesEffect::Refill(id) => refill(client, id).await,
    }
}

#[must_use]
pub fn refused(effect: MessagesEffect, cause: MembersError) -> MessagesEvent {
    match effect {
        MessagesEffect::List => MessagesEvent::Listed(Err(cause)),
        MessagesEffect::Directory => MessagesEvent::Directory(Err(cause)),
        MessagesEffect::Thread(id) => MessagesEvent::Thread {
            id,
            result: Err(cause),
        },
        MessagesEffect::Conversation(id) => MessagesEvent::Conversation {
            id,
            result: Err(cause),
        },
        MessagesEffect::Window(id) => MessagesEvent::Window {
            id,
            result: Err(cause),
        },
        MessagesEffect::Earlier { id, .. } => MessagesEvent::Earlier {
            id,
            result: Err(cause),
        },
        MessagesEffect::Send { id, .. } => MessagesEvent::Sent {
            id,
            result: Err(cause),
        },
        MessagesEffect::MarkRead { .. } => MessagesEvent::Marked(Err(cause)),
        MessagesEffect::Create(_) => MessagesEvent::Created(Err(cause)),
        MessagesEffect::Join(id) => MessagesEvent::Joined {
            id,
            result: Err(cause),
        },
        MessagesEffect::Leave { id, .. } => MessagesEvent::Left {
            id,
            result: Err(cause),
        },
        MessagesEffect::AddMember { id, .. } => MessagesEvent::MemberAdded {
            id,
            result: Err(cause),
        },
        MessagesEffect::Browse => MessagesEvent::Browsed(Err(cause)),
        MessagesEffect::Refill(id) => MessagesEvent::Refilled {
            id,
            result: Err(cause),
        },
    }
}
