//! What a press or a key on the approvals queue or on one request asks for.

use crate::row::RowRef;

/// What a press or a key in an Approvals view asks the section to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalsIntent {
    Open(RowRef),
    Close,
    Refresh,
    // Why: allow this one call; one that widens the sandbox asks once more.
    Allow(RowRef),
    // Why: allow for as long as the host's lasting grant holds.
    AllowLasting(RowRef),
    ConfirmWiden(RowRef),
    CancelWiden,
    OpenReason(RowRef),
    CancelReason,
    // Why: a denial takes the reason typed, when its stage is open.
    Deny(RowRef),
}
