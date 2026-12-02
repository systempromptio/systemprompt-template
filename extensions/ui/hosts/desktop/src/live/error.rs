//! Why a live operation failed, as the events the window reduces carry it.

use std::sync::Arc;

use rune::FileDialogError;
use systemprompt_device::accounts::AccountsError;
use systemprompt_engine::run::EngineError;
use systemprompt_engine::store::StoreError;
use systemprompt_harness::members::notifications::NotificationsError;

/// A failed live operation, cheap to clone so an event can carry it.
#[derive(Debug, Clone, thiserror::Error)]
pub enum LiveError {
    #[error(transparent)]
    Engine(Arc<EngineError>),
    #[error(transparent)]
    Store(Arc<StoreError>),
    #[error(transparent)]
    Accounts(Arc<AccountsError>),
    #[error(transparent)]
    Notifications(Arc<NotificationsError>),
    #[error(transparent)]
    Io(Arc<std::io::Error>),
    #[error(transparent)]
    Dialog(FileDialogError),
    #[error("the background task stopped: {0}")]
    Worker(#[source] Arc<tokio::task::JoinError>),
    #[error("Choose a project folder first")]
    NoProject,
    #[error("This system names no folder for the app's logs")]
    NoLogFolder,
}

macro_rules! shared_cause {
    ($($variant:ident($cause:ty)),* $(,)?) => {
        $(impl From<$cause> for LiveError {
            fn from(cause: $cause) -> Self {
                Self::$variant(Arc::new(cause))
            }
        })*
    };
}

shared_cause!(
    Engine(EngineError),
    Store(StoreError),
    Accounts(AccountsError),
    Notifications(NotificationsError),
    Io(std::io::Error),
    Worker(tokio::task::JoinError),
);

impl From<FileDialogError> for LiveError {
    fn from(cause: FileDialogError) -> Self {
        Self::Dialog(cause)
    }
}
