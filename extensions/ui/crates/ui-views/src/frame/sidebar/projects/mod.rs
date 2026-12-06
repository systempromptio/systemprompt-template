//! The projects in the sidebar, in the order the person chose.
//!
//! The host hands the projects already sorted by the order it saved
//! ([`sorted`]); the list draws them through the kit's drag list, so a
//! pointer drag shows a drop indicator where the project will land and Alt
//! with an arrow moves the focused one a place. Every move gives the host
//! the whole order back to save. Sessions without a project sit last, in
//! a row that never moves.

mod bindings;
mod order;
mod strings;
mod view;

pub use bindings::project_order_bindings;
pub use order::{ProjectPlace, added, move_project, sorted};
pub use view::{PROJECT_ADD_ROW_KEY, PROJECT_LIST_KEY, ProjectHost, project_list};

use systemprompt_identifiers::engine::ProjectId;
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::locale::Locale;

use crate::transcript::RowRef;

/// One project the sidebar lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarProject {
    pub id: ProjectId,
    pub name: String,
    pub sessions: usize,
}

/// Where the read of the projects stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ProjectLoad {
    #[default]
    Loading,
    Ready,
    Offline,
    Refused,
    Failed(String),
}

/// The project list's state: its words' language, the read, the projects
/// in their shown order, the count of sessions in no project, the project
/// open now and the drag in flight.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectOrder {
    pub locale: Locale,
    pub load: ProjectLoad,
    pub projects: Vec<SidebarProject>,
    pub other: Option<usize>,
    pub selected: Option<ProjectId>,
    pub reduced_motion: bool,
    pub drag: DragState,
}

impl ProjectOrder {
    #[must_use]
    pub fn order(&self) -> Vec<ProjectId> {
        self.projects.iter().map(|p| p.id.clone()).collect()
    }

    // Why: a drop or a keyboard move from one shown index to another; the
    // new order to save, or none when nothing moved.
    pub fn reorder(&mut self, from: usize, to: usize) -> Option<Vec<ProjectId>> {
        if from == to {
            return None;
        }
        systemprompt_ui_components::drag_list::move_item(&mut self.projects, from, to)
            .then(|| self.order())
    }

    // Why: the Open a press on the project at a shown index sends.
    #[must_use]
    pub fn open_at(&self, index: usize) -> Option<ProjectOrderIntent> {
        let project = self.projects.get(index)?;
        Some(ProjectOrderIntent::Open(RowRef(project.id.to_string())))
    }

    // Why: the move an intent names, by the row it carries.
    pub fn apply(&mut self, intent: &ProjectOrderIntent) -> Option<Vec<ProjectId>> {
        let (row, to) = match intent {
            ProjectOrderIntent::MoveEarlier(r) => (r, Step::Earlier),
            ProjectOrderIntent::MoveLater(r) => (r, Step::Later),
            ProjectOrderIntent::MoveFirst(r) => (r, Step::First),
            ProjectOrderIntent::MoveLast(r) => (r, Step::Last),
            _ => return None,
        };
        let from = self.projects.iter().position(|p| p.id.as_ref() == row.0)?;
        let last = self.projects.len().checked_sub(1)?;
        let to = match to {
            Step::Earlier => from.checked_sub(1)?,
            Step::Later => (from < last).then_some(from + 1)?,
            Step::First => 0,
            Step::Last => last,
        };
        self.reorder(from, to)
    }
}

#[derive(Clone, Copy)]
enum Step {
    Earlier,
    Later,
    First,
    Last,
}

/// What a press or a key on the project list asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectOrderIntent {
    Open(RowRef),
    MoveEarlier(RowRef),
    MoveLater(RowRef),
    MoveFirst(RowRef),
    MoveLast(RowRef),
    OpenOther,
    Retry,
    CancelDrag,
    // Why: a folder chosen in the platform's picker becomes a project
    // (DynWork's Add project item).
    Add,
}
