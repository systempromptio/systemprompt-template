//! The Messages destination's calls to the messaging member.

use systemprompt_messaging_wire::paths::{
    BASE, BEFORE_SEQ, CHANNELS, CONVERSATION, CONVERSATIONS, DIRECTORY, JOIN, LIMIT, MEMBER,
    MEMBERS, MESSAGES, READ, TURNS, UNREAD,
};
use systemprompt_messaging_wire::{
    AddMember, ChannelList, ConversationId, ConversationList, ConversationView, Directory,
    MarkRead, MessagePage, MessageView, PostMessage, RefillTurns, UnreadCounts,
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
pub fn at(path: &str, id: &ConversationId) -> String {
    format!("{BASE}{}", path.replace("{id}", &segment(id.as_str())))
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
    id: &ConversationId,
    before: Option<i64>,
) -> Result<Vec<MessageView>, MembersError> {
    let mut call = Call::get(
        "GET /api/messaging/conversations/{id}/messages",
        at(MESSAGES, id),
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
        MessagesEffect::Conversation(id) => {
            let call = Call::get(
                "GET /api/messaging/conversations/{id}",
                at(CONVERSATION, &id),
            );
            let result = client.get::<ConversationView>(call).await;
            MessagesEvent::Conversation { id, result }
        },
        MessagesEffect::Window(id) => {
            let result = history(client, &id, None).await;
            MessagesEvent::Window { id, result }
        },
        MessagesEffect::Earlier { id, before } => {
            let result = history(client, &id, Some(before)).await;
            MessagesEvent::Earlier { id, result }
        },
        MessagesEffect::Send {
            id,
            body,
            attachments,
            card,
        } => {
            let call = Call::post(
                "POST /api/messaging/conversations/{id}/messages",
                at(MESSAGES, &id),
            );
            let post = PostMessage {
                body,
                attachments: attachments.iter().map(ToString::to_string).collect(),
                card,
            };
            let result = client.json(call, Some(&post)).await;
            MessagesEvent::Sent { id, result }
        },
        MessagesEffect::MarkRead { id, seq } => {
            let call = Call::post("POST /api/messaging/conversations/{id}/read", at(READ, &id));
            MessagesEvent::Marked(done(client, call, Some(&MarkRead { seq })).await)
        },
        MessagesEffect::Create(create) => {
            let call = Call::post(
                "POST /api/messaging/conversations",
                format!("{BASE}{CONVERSATIONS}"),
            );
            MessagesEvent::Created(client.json(call, Some(&create)).await)
        },
        MessagesEffect::Join(id) => {
            let call = Call::post("POST /api/messaging/conversations/{id}/join", at(JOIN, &id));
            let result = done(client, call, None::<&()>).await;
            MessagesEvent::Joined { id, result }
        },
        MessagesEffect::Leave { id, user } => {
            let call = Call::delete(
                "DELETE /api/messaging/conversations/{id}/members/{user_id}",
                at(MEMBER, &id).replace("{user_id}", &segment(user.as_str())),
            );
            let result = done(client, call, None::<&()>).await;
            MessagesEvent::Left { id, result }
        },
        MessagesEffect::AddMember { id, member } => {
            let call = Call::post(
                "POST /api/messaging/conversations/{id}/members",
                at(MEMBERS, &id),
            );
            let result = done(client, call, Some(&AddMember { member })).await;
            MessagesEvent::MemberAdded { id, result }
        },
        MessagesEffect::Browse => {
            let call = Call::get("GET /api/messaging/channels", format!("{BASE}{CHANNELS}"));
            let result = client
                .get::<ChannelList>(call)
                .await
                .map(|list| list.channels);
            MessagesEvent::Browsed(result)
        },
        MessagesEffect::Refill(id) => {
            let call = Call::post(
                "POST /api/messaging/conversations/{id}/turns",
                at(TURNS, &id),
            );
            let result = done(client, call, Some(&RefillTurns { turns: None })).await;
            MessagesEvent::Refilled { id, result }
        },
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
