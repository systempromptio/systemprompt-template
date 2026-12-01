//! What the window and the live tour both read from the services: a
//! project's sessions with their subagent children, and what an address's
//! discovery admits.

use std::path::Path;

use systemprompt_device::client::SpClient;
use systemprompt_engine::store::{SessionId, StoreError};
use systemprompt_harness::client::screen::destinations::{DestinationsModel, destinations_model};

use super::effect::Listed;
use super::services::Services;

// Why: the roots the engine lists, and each one's subagent sessions read
// from the store off the runtime's threads.
pub(super) async fn list(s: &Services, directory: &Path) -> Result<Listed, String> {
    let roots = s.engine.list(directory).await.map_err(|e| e.to_string())?;
    let store = s.store.clone();
    let parents: Vec<SessionId> = roots.iter().map(|root| root.id.clone()).collect();
    let children = tokio::task::spawn_blocking(move || {
        let mut all = Vec::new();
        for parent in &parents {
            all.extend(store.child_sessions(parent)?);
        }
        Ok::<_, StoreError>(all)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    Ok(Listed { roots, children })
}

// Why: what an address's discovery says it admits, read as destinations;
// an address that answers nothing states nothing.
pub(super) async fn discover(s: &Services, address: &str) -> DestinationsModel {
    let Ok(client) = SpClient::new(address, s.http.clone()) else {
        return DestinationsModel::unstated();
    };
    client
        .probe()
        .await
        .ok()
        .map_or_else(DestinationsModel::unstated, |found| {
            destinations_model(found.discovery.harness.as_ref(), None)
        })
}
