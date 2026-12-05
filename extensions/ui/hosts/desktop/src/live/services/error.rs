//! Why the live services failed to start, one variant per step of
//! [`super::Services::start`].

use systemprompt_device::accounts::AccountsError;
use systemprompt_device::client::HttpClientError;
use systemprompt_engine::llm::TransportError;
use systemprompt_engine::run::EngineError;
use systemprompt_engine::store::StoreError;
use systemprompt_harness::extension::ExtensionError;
use systemprompt_harness::sync::SyncError;

/// Why startup stopped, named for the person reading the terminal.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("the data directory {path} could not be created: {source}")]
    Directories {
        path: String,
        source: std::io::Error,
    },
    #[error("the session store could not be opened: {0}")]
    Store(#[source] StoreError),
    #[error("the instance HTTP client could not be built: {0}")]
    Http(#[source] HttpClientError),
    #[error("the saved accounts could not be opened: {0}")]
    Accounts(#[source] AccountsError),
    #[error("the model HTTP client could not be built: {0}")]
    Transport(#[source] TransportError),
    #[error("the linked extensions could not be assembled: {0}")]
    Extensions(#[source] ExtensionError),
    #[error("the wired extensions' contributions could not be assembled")]
    Assembly(#[source] systemprompt_harness::contract::DeviceSlotError),
    #[error("the linked extensions could not be assembled: the {0} extension shared nothing")]
    Unshared(&'static str),
    #[error("the engine could not be started: {0}")]
    Engine(#[source] EngineError),
    #[error("the live sync could not be started: {0}")]
    Sync(#[source] SyncError),
}
