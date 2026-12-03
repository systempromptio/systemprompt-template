//! What remote control asks the handle to do, and what comes back.

use systemprompt_harness::members::remote::RemoteDeskView;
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
    Failed(String),
}

/// What the handle answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteEvent {
    View(RemoteDeskView),
    Paired(Result<(), PairFailure>),
    // Why: a switch, rename or revoke ended; `Err` names why it did not.
    Done(Result<(), String>),
    Ticked(i64),
}
