//! What the window and the live tour both read from the services: a
//! project's sessions with their subagent children, and what an address's
//! discovery admits.

use std::path::Path;

use systemprompt_device::client::SpClient;
use systemprompt_engine::run::EngineError;
use systemprompt_engine::store::{SessionId, StoreError};
use systemprompt_harness::client::screen::destinations::{DestinationsModel, destinations_model};

use super::effect::{Listed, Loaded};
use super::error::LiveError;
use super::services::Services;

// Why: the roots the engine lists, and each one's subagent sessions read
// from the store off the runtime's threads.
pub async fn list(s: &Services, directory: &Path) -> Result<Listed, LiveError> {
    let roots = s.engine.list(directory).await?;
    let store = s.store.clone();
    let parents: Vec<SessionId> = roots.iter().map(|root| root.id.clone()).collect();
    let children = tokio::task::spawn_blocking(move || {
        let mut all = Vec::new();
        for parent in &parents {
            all.extend(store.child_sessions(parent)?);
        }
        Ok::<_, StoreError>(all)
    })
    .await??;
    Ok(Listed { roots, children })
}

// Why: what an address's discovery says it admits, read as destinations;
// an address that answers nothing states nothing.
pub async fn discover(s: &Services, address: &str) -> DestinationsModel {
    let Ok(client) = SpClient::new(address, s.http.clone()) else {
        return DestinationsModel::unstated();
    };
    client
        .probe()
        .await
        .ok()
        .map_or_else(DestinationsModel::unstated, |found| {
            destinations_model(found.discovery.host_offer.as_ref(), None)
        })
}

// Why: the wait doubles from one second per attempt up to a minute.
#[must_use]
pub fn probe_wait(attempt: u32) -> std::time::Duration {
    std::time::Duration::from_secs(1u64 << attempt.min(6)).min(std::time::Duration::from_secs(60))
}

pub async fn rediscover(s: &Services, address: String, attempt: u32) -> super::Event {
    if attempt > 0 {
        tokio::time::sleep(probe_wait(attempt)).await;
    }
    super::Event::Discovered(discover(s, &address).await)
}

// Why: a session as the window opens it: its row, messages and what waits on
// it.
pub async fn load(s: &Services, id: &SessionId) -> Result<Loaded, EngineError> {
    let session = s.engine.get(id).await?;
    let messages = s.engine.messages(id).await?;
    Ok(Loaded {
        session,
        messages,
        permissions: s.engine.pending_permissions(),
        questions: s.engine.pending_questions(),
        status: s.engine.status(id),
    })
}
