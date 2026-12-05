//! The messaging stream followed for the window's whole life.
//!
//! While an instance is signed in, its `/api/messaging/stream` is read and
//! every frame posted; a dropped stream is opened again after a capped backoff
//! and, once open again on the same instance, posted as a resync, since frames
//! were missed. Signing out or switching instance ends the stream in hand; the
//! next instance followed starts afresh.

use std::time::{Duration, Instant};

use systemprompt_messaging_wire::StreamFrame;
use systemprompt_messaging_wire::paths::{BASE, STREAM};

use super::client::{Call, MembersClient};
use super::error::MembersError;
use super::extension::MembersHandle;
use super::messages_sse::EventStream;

const NO_INSTANCE: Duration = Duration::from_secs(2);
const FIRST_BACKOFF: Duration = Duration::from_secs(1);
const MAX_BACKOFF: Duration = Duration::from_secs(30);
const CHECK: Duration = Duration::from_secs(5);
const IDLE: Duration = Duration::from_secs(60);
const SETTLED: Duration = Duration::from_secs(5);

#[must_use]
pub fn next_backoff(backoff: Duration) -> Duration {
    backoff.saturating_mul(2).min(MAX_BACKOFF)
}

fn call() -> Call {
    Call::get("GET /api/messaging/stream", format!("{BASE}{STREAM}"))
}

fn still(handle: &MembersHandle, client: &MembersClient) -> bool {
    handle.client().is_some_and(|held| held.same(client))
}

async fn read_all<F: Fn(StreamFrame) + Sync>(
    handle: &MembersHandle,
    client: &MembersClient,
    stream: &mut EventStream,
    heard: &F,
) -> bool {
    let mut framed = false;
    loop {
        match tokio::time::timeout(CHECK, stream.next()).await {
            Ok(Ok(Some((event, data)))) => {
                framed = true;
                match StreamFrame::try_from((event.as_str(), data.as_str())) {
                    Ok(frame) => heard(frame),
                    Err(unknown) => tracing::debug!(%unknown, "a messaging frame was skipped"),
                }
            },
            Ok(Ok(None)) => return framed,
            Ok(Err(cause)) => {
                tracing::debug!(error = %cause, "the messaging stream broke");
                return framed;
            },
            Err(_) => {
                if stream.idle() > IDLE {
                    tracing::debug!("the messaging stream went quiet");
                    return framed;
                }
            },
        }
        if !still(handle, client) {
            return framed;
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
                if again {
                    heard(StreamFrame::Resync);
                }
                let opened = Instant::now();
                let framed = read_all(&handle, &client, &mut stream, &heard).await;
                if framed || opened.elapsed() >= SETTLED {
                    backoff = FIRST_BACKOFF;
                }
                tokio::time::sleep(backoff).await;
                backoff = next_backoff(backoff);
            },
            Err(MembersError::Forbidden) => {
                tracing::debug!("the messaging stream was refused; waiting for other credentials");
                while still(&handle, &client) {
                    tokio::time::sleep(NO_INSTANCE).await;
                }
                followed = None;
            },
            Err(cause) => {
                tracing::debug!(error = %cause, "the messaging stream did not open");
                tokio::time::sleep(backoff).await;
                backoff = next_backoff(backoff);
            },
        }
    }
}
