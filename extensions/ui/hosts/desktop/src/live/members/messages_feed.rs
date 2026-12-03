//! The messaging stream followed for the window's whole life: while an
//! instance is signed in, its `/api/messaging/stream` is read and every
//! frame posted; a dropped stream is opened again after a capped backoff
//! and, once open again on the same instance, posted as a resync, since
//! frames were missed. Signing out or switching instance ends the stream
//! in hand; the next instance followed starts afresh.

use std::time::Duration;

use systemprompt_messaging_wire::StreamFrame;
use systemprompt_messaging_wire::paths::{BASE, STREAM};

use super::client::{Call, MembersClient};
use super::extension::MembersHandle;
use super::messages_sse::EventStream;

const NO_INSTANCE: Duration = Duration::from_secs(2);
const FIRST_BACKOFF: Duration = Duration::from_secs(1);
const MAX_BACKOFF: Duration = Duration::from_secs(30);
const CHECK: Duration = Duration::from_secs(5);
const IDLE: Duration = Duration::from_secs(60);

fn call() -> Call {
    Call::get("GET /api/messaging/stream", format!("{BASE}{STREAM}"))
}

fn still(handle: &MembersHandle, client: &MembersClient) -> bool {
    handle.client().is_some_and(|held| held.same(client))
}

async fn read_all<F: Fn(StreamFrame)>(
    handle: &MembersHandle,
    client: &MembersClient,
    stream: &mut EventStream,
    heard: &F,
) {
    loop {
        match tokio::time::timeout(CHECK, stream.next()).await {
            Ok(Ok(Some((event, data)))) => {
                match StreamFrame::try_from((event.as_str(), data.as_str())) {
                    Ok(frame) => heard(frame),
                    Err(unknown) => tracing::debug!(%unknown, "a messaging frame was skipped"),
                }
            },
            Ok(Ok(None)) => return,
            Ok(Err(cause)) => {
                tracing::debug!(error = %cause, "the messaging stream broke");
                return;
            },
            Err(_) => {
                if stream.idle() > IDLE {
                    tracing::debug!("the messaging stream went quiet");
                    return;
                }
            },
        }
        if !still(handle, client) {
            return;
        }
    }
}

pub async fn follow<F: Fn(StreamFrame) + Send + Sync + 'static>(handle: MembersHandle, heard: F) {
    let mut followed: Option<MembersClient> = None;
    let mut backoff = FIRST_BACKOFF;
    loop {
        let Some(client) = handle.client() else {
            followed = None;
            backoff = FIRST_BACKOFF;
            tokio::time::sleep(NO_INSTANCE).await;
            continue;
        };
        let again = followed.as_ref().is_some_and(|f| f.same(&client));
        if !again {
            backoff = FIRST_BACKOFF;
        }
        followed = Some(client.clone());
        match client.stream(call()).await {
            Ok(mut stream) => {
                backoff = FIRST_BACKOFF;
                if again {
                    heard(StreamFrame::Resync);
                }
                read_all(&handle, &client, &mut stream, &heard).await;
                tokio::time::sleep(FIRST_BACKOFF).await;
            },
            Err(cause) => {
                tracing::debug!(error = %cause, "the messaging stream did not open");
                tokio::time::sleep(backoff).await;
                backoff = backoff.saturating_mul(2).min(MAX_BACKOFF);
            },
        }
    }
}
