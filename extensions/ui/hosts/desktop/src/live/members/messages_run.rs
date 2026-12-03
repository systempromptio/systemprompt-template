//! The Messages destination's calls to the messaging member.

use super::client::{Call, MembersClient};
use super::error::MembersError;
use super::messages::{MessagesEffect, MessagesEvent};
use super::wire_messages::{ConversationList, MarkRead, MessagePage, PostMessage, UnreadCounts};

const BASE: &str = "/api/messaging";
const PAGE: &str = "100";

async fn list(
    client: &MembersClient,
) -> Result<(Vec<super::wire_messages::ConversationView>, u64), MembersError> {
    let list: ConversationList = client
        .get(Call::get(
            "GET /api/messaging/conversations",
            format!("{BASE}/conversations"),
        ))
        .await?;
    let unread: UnreadCounts = client
        .get(Call::get(
            "GET /api/messaging/unread",
            format!("{BASE}/unread"),
        ))
        .await?;
    Ok((list.conversations, u64::try_from(unread.total).unwrap_or(0)))
}

pub async fn run(client: &MembersClient, effect: MessagesEffect) -> MessagesEvent {
    match effect {
        MessagesEffect::List => MessagesEvent::Listed(list(client).await),
        MessagesEffect::Thread(id) => {
            let call = Call::get(
                "GET /api/messaging/conversations/{id}/messages",
                format!("{BASE}/conversations/{id}/messages"),
            )
            .with("limit", PAGE);
            let result = client
                .get::<MessagePage>(call)
                .await
                .map(|page| page.messages);
            MessagesEvent::Thread { id, result }
        },
        MessagesEffect::Send {
            id,
            body,
            attachments,
        } => {
            let call = Call::post(
                "POST /api/messaging/conversations/{id}/messages",
                format!("{BASE}/conversations/{id}/messages"),
            );
            let post = PostMessage {
                body,
                attachments: attachments.iter().map(ToString::to_string).collect(),
            };
            let result = client.json(call, Some(&post)).await;
            MessagesEvent::Sent { id, result }
        },
        MessagesEffect::MarkRead { id, seq } => {
            let call = Call::post(
                "POST /api/messaging/conversations/{id}/read",
                format!("{BASE}/conversations/{id}/read"),
            );
            MessagesEvent::Marked(client.send(call, Some(&MarkRead { seq })).await.map(|_| ()))
        },
    }
}

#[must_use]
pub fn refused(effect: MessagesEffect, cause: MembersError) -> MessagesEvent {
    match effect {
        MessagesEffect::List => MessagesEvent::Listed(Err(cause)),
        MessagesEffect::Thread(id) => MessagesEvent::Thread {
            id,
            result: Err(cause),
        },
        MessagesEffect::Send { id, .. } => MessagesEvent::Sent {
            id,
            result: Err(cause),
        },
        MessagesEffect::MarkRead { .. } => MessagesEvent::Marked(Err(cause)),
    }
}
