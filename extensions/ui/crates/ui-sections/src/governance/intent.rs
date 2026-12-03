//! What a press or a key in a Governance page asks for.

use super::model::DecisionFilter;
use crate::row::RowRef;

/// What a press or a key in a Governance view asks the section to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GovernanceIntent {
    Refresh,
    Open(RowRef),
    Close,
    Search,
    ClearSearch,
    Show(DecisionFilter),
    // Why: the filter's choices opened (a sheet on a phone) and put away.
    ChooseFilter,
    CloseFilter,
    More,
    OpenRule(RowRef),
    OpenRules,
    AskAccess(RowRef),
}
