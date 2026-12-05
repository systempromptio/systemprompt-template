//! What remote control asks the handle to do, and what comes back.

use std::sync::Arc;

use systemprompt_device_members::remote::{RemoteDeskError, RemoteDeskView};
use systemprompt_ui_views::transcript::RowRef;

/// A call on core's remote member; a phone is named by its peer id's hex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteEffect {
    SetEnabled(bool),
    Pair,
    CancelPairing,
    Rename { phone: RowRef, name: String },
    Revoke(Vec<RowRef>),
    // Why: the pairing countdown moves a second at a time.
    Tick,
}

/// Why a pairing code was not shown: the instance refused the account, or
/// the call failed with the handle's own words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairFailure {
    Refused,
    Failed(RemoteFault),
}

/// Why a remote-control change did not go through, its cause kept whole.
#[derive(Debug, Clone, thiserror::Error)]
#[error(transparent)]
pub struct RemoteFault(Arc<RemoteDeskError>);

impl From<RemoteDeskError> for RemoteFault {
    fn from(cause: RemoteDeskError) -> Self {
        Self(Arc::new(cause))
    }
}

// Why: the cause has no equality of its own; two faults are one when they
// share it.
impl PartialEq for RemoteFault {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for RemoteFault {}

/// What the handle answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteEvent {
    View(Box<RemoteDeskView>),
    Paired(Result<(), PairFailure>),
    // Why: a switch, rename or revoke ended; `Err` names why it did not.
    Done(Result<(), RemoteFault>),
    Ticked(i64),
}
