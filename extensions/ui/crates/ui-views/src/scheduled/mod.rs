//! Scheduled: the routines an agent runs by itself, as Dynwork draws them.
//!
//! The [`list`] of every task in tabs (mine, shared, cloud, paused) with
//! status chips, filters by state and owner, search, sort, the next and last
//! run, row menus and bulk selection; the [`detail`] of one task with its
//! schedule in words, prompt, agent, model, credentials, recent runs, enable
//! switch and the history of its changes. Views are pure: the host owns the
//! state, maps core's routines onto [`model`] and acts on each intent.

pub mod credentials;
pub mod detail;
pub mod form;
pub mod list;
pub mod model;
pub mod proposals;
pub mod runs;
pub mod strings;

use systemprompt_ui_components::multiselect::Pick;
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;
use model::{RoutineSort, ScheduledTab};

/// What a press or a key in a Scheduled view asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduledIntent {
    ShowTab(ScheduledTab),
    PickStates(Pick),
    PickOwners(Pick),
    Search,
    ClearSearch,
    SortBy(RoutineSort),
    NewTask,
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

/// How a Scheduled view hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, ScheduledIntent);

/// The host's lens onto the list's search field and its intent handler.
#[derive(Debug)]
pub struct ScheduledHost<S> {
    pub search: fn(&mut S) -> &mut TextEdit,
    pub send: Dispatch<S>,
}

impl<S> Clone for ScheduledHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ScheduledHost<S> {}
