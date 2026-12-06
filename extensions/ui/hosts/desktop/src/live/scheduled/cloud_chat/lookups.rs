//! The cloud conversations a person looks up from Scheduled: the list, which
//! of them are running, and one transcript. Each lookup answers within a
//! budget: an instance that does not serve the chats routes answers Withheld
//! at once, and one that does not answer in time answers Late, so the page
//! shows why and offers Retry instead of waiting out the transport.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use systemprompt_device_members::routines::chats::{
    ChatEventBody, ChatLogEvent, ChatThreadId, ChatsApi, ChatsError, CloudChatMessage,
};

// Why: long enough for a signed-in instance to answer a page, well short of
// the transport's own thirty seconds.
pub const BUDGET: Duration = Duration::from_secs(8);

#[derive(Debug, Clone)]
pub enum Lookup<T> {
    Found(T),
    Withheld,
    Late,
    Failed(Arc<ChatsError>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudConversation {
    pub id: ChatThreadId,
    pub title: String,
    pub running: bool,
}

// Why: a route the instance does not mount answers its own 404, 405 or 501
// with no chat fault, or a page that is not JSON; neither is a chat refusal.
#[must_use]
pub const fn route_missing(error: &ChatsError) -> bool {
    match error {
        ChatsError::Refused { status, key } => key.is_empty() && matches!(status, 404 | 405 | 501),
        ChatsError::Protocol { .. } => true,
        _ => false,
    }
}

fn settled<T>(answer: Result<T, ChatsError>) -> Lookup<T> {
    match answer {
        Ok(found) => Lookup::Found(found),
        Err(error) if route_missing(&error) => Lookup::Withheld,
        Err(error) => Lookup::Failed(Arc::new(error)),
    }
}

async fn bounded<T>(budget: Duration, work: impl Future<Output = Lookup<T>>) -> Lookup<T> {
    tokio::time::timeout(budget, work)
        .await
        .unwrap_or(Lookup::Late)
}

// Why: a thread is running while its last execution event is a start.
#[must_use]
pub fn is_running(log: &[ChatLogEvent]) -> bool {
    log.iter()
        .rev()
        .find_map(|event| match event.body() {
            ChatEventBody::ExecutionStarted { .. } => Some(true),
            ChatEventBody::ExecutionSucceeded
            | ChatEventBody::ExecutionFailed { .. }
            | ChatEventBody::ExecutionInterrupted => Some(false),
            _ => None,
        })
        .unwrap_or(false)
}

pub async fn list(api: &dyn ChatsApi, budget: Duration) -> Lookup<Vec<CloudConversation>> {
    bounded(budget, async {
        settled(api.changes(None, None).await.map(|page| {
            page.threads
                .into_iter()
                .filter(|thread| !thread.deleted)
                .map(|thread| CloudConversation {
                    id: thread.id,
                    title: thread.title,
                    running: false,
                })
                .collect()
        }))
    })
    .await
}

pub async fn running(
    api: &dyn ChatsApi,
    budget: Duration,
    rows: Vec<CloudConversation>,
) -> Lookup<Vec<CloudConversation>> {
    bounded(budget, async {
        let mut marked = Vec::with_capacity(rows.len());
        for mut row in rows {
            match settled(api.replay(&row.id, 0).await) {
                Lookup::Found(log) => row.running = is_running(&log),
                Lookup::Withheld => return Lookup::Withheld,
                Lookup::Late => return Lookup::Late,
                Lookup::Failed(error) => return Lookup::Failed(error),
            }
            marked.push(row);
        }
        Lookup::Found(marked)
    })
    .await
}

pub async fn get(
    api: &dyn ChatsApi,
    budget: Duration,
    id: &ChatThreadId,
) -> Lookup<Vec<CloudChatMessage>> {
    bounded(budget, async {
        settled(api.messages(id, None, None).await.map(|page| page.messages))
    })
    .await
}
