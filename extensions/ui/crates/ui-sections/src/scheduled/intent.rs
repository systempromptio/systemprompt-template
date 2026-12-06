//! What a press or a key in a Scheduled list or detail asks for.

use systemprompt_ui_components::multiselect::Pick;

use super::model::{RoutineSort, ScheduledTab};
use crate::row::RowRef;

/// What a press or a key in a Scheduled view asks the section to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduledIntent {
    ShowTab(ScheduledTab),
    PickStates(Pick),
    PickOwners(Pick),
    Search,
    ClearSearch,
    SortBy(RoutineSort),
    NewTask,
    CreateWithChat,
    Retry,
    Open(RowRef),
    ToggleMenu(RowRef),
    CloseMenu,
    RunNow(RowRef),
    Pause(RowRef),
    Resume(RowRef),
    Duplicate(RowRef),
    AskDelete(RowRef),
    ConfirmDelete,
    CancelDelete,
    ToggleSelect(RowRef),
    SelectAll,
    ClearSelection,
    PauseSelected,
    ResumeSelected,
    AskDeleteSelected,
    Back,
    Edit(RowRef),
    ToggleEnabled(RowRef),
    OpenRun(RowRef),
    AllRuns(RowRef),
    MoveHere(RowRef),
}
