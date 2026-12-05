//! The caller's server-sent event stream.
//!
//! One frame per committed write to a conversation the caller belongs to:
//! `event: conversation` with the conversation id as data, from which the
//! client re-reads that conversation and its newest messages. `event: resync`
//! asks the client to re-read everything, sent when the replica's `LISTEN`
//! link comes back or the stream fell behind the fan-out. Read access is
//! checked when each frame is sent (a member, or a reader of a public channel
//! or agent-only conversation), so a member removed from a private channel
//! stops hearing about it at once.

use std::convert::Infallible;

use axum::Extension;
use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, KeepAliveStream, Sse};
use futures_util::stream::{self, BoxStream, StreamExt};
use systemprompt::identifiers::UserId;
use systemprompt::models::RequestContext;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

use super::MessagingState;
use crate::realtime::Wake;

type Frames = BoxStream<'static, Result<Event, Infallible>>;

struct Cursor {
    state: MessagingState,
    user: UserId,
    wakes: broadcast::Receiver<Wake>,
}

pub(super) async fn stream(
    State(state): State<MessagingState>,
    Extension(req_ctx): Extension<RequestContext>,
) -> Sse<KeepAliveStream<Frames>> {
    let wakes = state.service().notifier().subscribe();
    let user = req_ctx.user_id().clone();
    let unread = match state.service().unread(&user).await {
        Ok(counts) => counts.total,
        Err(error) => {
            tracing::warn!(%error, "messaging stream could not read unread counts");
            0
        },
    };
    let cursor = Cursor { state, user, wakes };
    let ready = stream::once(async move {
        Ok(Event::default()
            .event("ready")
            .data(format!("{{\"unread\":{unread}}}")))
    });
    let frames = stream::unfold(cursor, |mut cursor| async move {
        let event = next_frame(&mut cursor).await?;
        Some((Ok(event), cursor))
    });
    Sse::new(ready.chain(frames).boxed()).keep_alive(KeepAlive::default())
}

async fn next_frame(cursor: &mut Cursor) -> Option<Event> {
    loop {
        match cursor.wakes.recv().await {
            Ok(Wake::Conversation(conversation)) => {
                match cursor
                    .state
                    .service()
                    .can_read(&conversation, &cursor.user)
                    .await
                {
                    Ok(true) => {
                        return Some(
                            Event::default()
                                .event("conversation")
                                .data(conversation.as_str()),
                        );
                    },
                    Ok(false) => {},
                    Err(error) => {
                        tracing::warn!(%error, "messaging stream access check failed");
                        return Some(Event::default().event("resync").data("{}"));
                    },
                }
            },
            Ok(Wake::Resync) | Err(RecvError::Lagged(_)) => {
                return Some(Event::default().event("resync").data("{}"));
            },
            Err(RecvError::Closed) => return None,
        }
    }
}
