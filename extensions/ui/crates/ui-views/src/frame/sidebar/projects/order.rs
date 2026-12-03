//! The saved order of the projects: projects new to it join at its end,
//! a move puts one project before or after another, and a step moves one
//! past its shown neighbour. Projects saved but not shown keep their place.

use systemprompt_identifiers::engine::ProjectId;

use super::SidebarProject;

/// Which side of the target a moved project lands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectPlace {
    Before,
    After,
}

// Why: the saved order with every shown project it lacks appended, in the
// order they are shown; none when it already holds them all.
#[must_use]
pub fn added(saved: &[ProjectId], shown: &[ProjectId]) -> Option<Vec<ProjectId>> {
    let mut next = saved.to_vec();
    for id in shown {
        if !next.contains(id) {
            next.push(id.clone());
        }
    }
    (next.len() != saved.len()).then_some(next)
}

// Why: the projects sorted by the saved order, those it does not name
// after them in the order they came.
#[must_use]
pub fn sorted(saved: &[ProjectId], mut projects: Vec<SidebarProject>) -> Vec<SidebarProject> {
    projects.sort_by_key(|p| {
        saved
            .iter()
            .position(|id| *id == p.id)
            .unwrap_or(usize::MAX)
    });
    projects
}

// Why: `id` moved just before or after `target`; none when nothing moves.
#[must_use]
pub fn move_project(
    order: &[ProjectId],
    id: &ProjectId,
    target: &ProjectId,
    place: ProjectPlace,
) -> Option<Vec<ProjectId>> {
    if id == target || !order.contains(id) || !order.contains(target) {
        return None;
    }
    let mut rest: Vec<ProjectId> = order.iter().filter(|p| *p != id).cloned().collect();
    let at = rest.iter().position(|p| p == target)? + usize::from(place == ProjectPlace::After);
    rest.insert(at, id.clone());
    (rest != order).then_some(rest)
}

// Why: `id` moved one place among the shown projects, past its shown
// neighbour; none at either end.
#[must_use]
pub fn step_project(
    order: &[ProjectId],
    shown: &[ProjectId],
    id: &ProjectId,
    later: bool,
) -> Option<Vec<ProjectId>> {
    let at = shown.iter().position(|p| p == id)?;
    let (neighbour, place) = if later {
        (shown.get(at + 1)?, ProjectPlace::After)
    } else {
        (shown.get(at.checked_sub(1)?)?, ProjectPlace::Before)
    };
    move_project(order, id, neighbour, place)
}
