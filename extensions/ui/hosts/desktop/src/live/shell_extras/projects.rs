//! The sidebar's projects in the order the person chose, kept per
//! instance in the harness instance ledger the window saves, so a move
//! survives a restart.
//!
//! A project seen for the first time joins the end of the saved order, as
//! the desktop app has always placed one; a drag or a keyboard move saves the
//! whole order.

use std::collections::BTreeMap;
use std::path::Path;

use systemprompt_device::protocol::ids::AccountId;
use systemprompt_harness::client::instances::{InstanceLedger, ProjectPlace};
use systemprompt_identifiers::engine::ProjectId;
use systemprompt_models::session::Session;
use systemprompt_ui_views::components::drag_list::DragState;
use systemprompt_ui_views::frame::projects::{
    ProjectHost, ProjectLoad, ProjectOrder, ProjectOrderIntent, SidebarProject, sorted,
};
use systemprompt_ui_views::transcript::RowRef;

use super::ExtrasHost;
use crate::live::projects::folder_name;

/// The project list's state for the active instance.
#[derive(Debug, Default)]
pub struct ProjectShelf {
    account: Option<AccountId>,
    pub order: ProjectOrder,
}

/// One saved move: a project placed before or after a shown neighbour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMove {
    pub account: AccountId,
    pub project: ProjectId,
    pub target: ProjectId,
    pub place: ProjectPlace,
}

impl ProjectMove {
    // Why: the move applied to the ledger the window saves; true when the
    // saved order changed.
    pub fn on(&self, ledger: &mut InstanceLedger) -> bool {
        ledger.move_project(&self.account, &self.project, &self.target, self.place)
    }
}

impl ProjectShelf {
    // Why: the projects the session list holds for an instance, sorted by
    // the order the ledger saved for it.
    pub fn show(
        &mut self,
        ledger: &InstanceLedger,
        account: &AccountId,
        projects: Vec<SidebarProject>,
    ) {
        let saved = ledger.project_order(account);
        self.account = Some(account.clone());
        self.order.projects = sorted(saved, projects);
        self.order.load = ProjectLoad::Ready;
    }

    // Why: a drop from one shown index to another, as the move to save.
    pub fn moved(&mut self, from: usize, to: usize) -> Option<ProjectMove> {
        self.order.reorder(from, to)?;
        self.keep(to)
    }

    // Why: a keyboard or palette move, as the move to save.
    pub fn apply(&mut self, intent: &ProjectOrderIntent) -> Option<ProjectMove> {
        self.order.apply(intent)?;
        let (ProjectOrderIntent::MoveEarlier(RowRef(row))
        | ProjectOrderIntent::MoveLater(RowRef(row))
        | ProjectOrderIntent::MoveFirst(RowRef(row))
        | ProjectOrderIntent::MoveLast(RowRef(row))) = intent
        else {
            return None;
        };
        let at = self
            .order
            .projects
            .iter()
            .position(|p| p.id.as_ref() == row)?;
        self.keep(at)
    }

    // Why: the project now at `at` saved beside its shown neighbour, so
    // projects saved but not shown keep their place.
    fn keep(&self, at: usize) -> Option<ProjectMove> {
        let shown = &self.order.projects;
        let moved = shown.get(at)?;
        let (target, place) = match at.checked_sub(1).and_then(|i| shown.get(i)) {
            Some(before) => (before, ProjectPlace::After),
            None => (shown.get(at + 1)?, ProjectPlace::Before),
        };
        Some(ProjectMove {
            account: self.account.clone()?,
            project: moved.id.clone(),
            target: target.id.clone(),
            place,
        })
    }
}

// Why: the projects the session list names, each by its folder, with
// its count of sessions, in the order they first appear.
#[must_use]
pub fn projects_of(sessions: &[Session]) -> Vec<SidebarProject> {
    let mut counts: BTreeMap<&ProjectId, usize> = BTreeMap::new();
    let mut out: Vec<SidebarProject> = Vec::new();
    for session in sessions {
        let count = counts.entry(&session.project_id).or_default();
        *count += 1;
        if *count == 1 {
            out.push(SidebarProject {
                id: session.project_id.clone(),
                name: folder_name(Path::new(&session.directory)),
                sessions: 0,
            });
        }
    }
    for project in &mut out {
        project.sessions = counts.get(&project.id).copied().unwrap_or_default();
    }
    out
}

#[must_use]
pub fn project_host<S: ExtrasHost>() -> ProjectHost<S> {
    ProjectHost {
        drag: drag::<S>,
        moved: moved::<S>,
        send: send::<S>,
        pressed: pressed::<S>,
    }
}

fn drag<S: ExtrasHost>(s: &mut S) -> &mut DragState {
    &mut s.extras().projects.order.drag
}

fn moved<S: ExtrasHost>(s: &mut S, from: usize, to: usize) {
    if let Some(change) = s.extras().projects.moved(from, to) {
        s.save_order(&change);
    }
}

fn pressed<S: ExtrasHost>(s: &mut S, index: usize) {
    if let Some(intent) = s.extras().projects.order.open_at(index) {
        send(s, intent);
    }
}

fn send<S: ExtrasHost>(s: &mut S, intent: ProjectOrderIntent) {
    match intent {
        ProjectOrderIntent::Open(RowRef(row)) => {
            if let Ok(id) = ProjectId::parse(&row) {
                s.open_project(&id);
            }
        },
        ProjectOrderIntent::CancelDrag => s.extras().projects.order.drag = DragState::default(),
        ProjectOrderIntent::Add => s.add_project(),
        ProjectOrderIntent::Retry => s.retry_projects(),
        // Why: every engine session belongs to a project, so the host never
        // lists an «other» row and its entry is not offered.
        ProjectOrderIntent::OpenOther => {},
        moved => {
            if let Some(change) = s.extras().projects.apply(&moved) {
                s.save_order(&change);
            }
        },
    }
}
