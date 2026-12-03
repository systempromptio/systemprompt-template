//! What a press or a key in a Brain page asks for.

use super::model::{BrainTab, FactAct, FactStatus};
use crate::row::RowRef;

/// What a press or a key in a Brain view asks the section to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainIntent {
    Refresh,
    Tab(BrainTab),
    Open(RowRef),
    Close,
    Search,
    ClearSearch,
    // Why: the filter's choices opened (a sheet on a phone); a status is
    // toggled while they stand, and they are put away with `Dismiss`.
    ChooseFilter,
    ToggleStatus(FactStatus),
    ClearFilter,
    More,
    // Why: on the open fact. One that takes a reason asks for it first.
    Act(FactAct),
    SubmitReason,
    AddFact,
    SubmitFact,
    EditFields,
    SaveFields,
    AskErase,
    Erase,
    // Why: whatever stands over the page is put away, nothing sent.
    Dismiss,
    Approve(RowRef),
    Reject(RowRef),
}
