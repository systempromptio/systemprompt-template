//! Which farm tasks the runs panel lists: every one, or one routine's, by
//! its id; a routine no longer in the store lists none.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use systemprompt_device_members::routines::farm::FarmTask;
use systemprompt_routines::model::{RoutineId, RunId};
use systemprompt_routines::store::StoredRoutines;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::scheduled::runs::RunsScope;

use super::RunsDesk;
use super::map::row_of;

// Why: the keys a launch names its routine under in the task's origin
// context, as Scheduled's own launches and the farm's routines write them.
const ROUTINE_KEYS: [&str; 2] = ["routineId", "routine"];

/// The routine the panel is scoped to: its id, the runs the store records
/// for it, and whether the store still holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunsRoutine {
    pub id: RoutineId,
    pub name: String,
    pub runs: BTreeSet<RunId>,
    pub kept: bool,
}

impl RunsRoutine {
    #[must_use]
    pub fn of(store: Option<&StoredRoutines>, id: RoutineId) -> Self {
        let stored = store.and_then(|s| s.routine(&id));
        let runs = store
            .map(|s| {
                s.runs
                    .iter()
                    .filter(|run| run.routine == id)
                    .map(|run| run.id.clone())
                    .collect()
            })
            .unwrap_or_default();
        Self {
            name: stored
                .map(|s| s.definition.name.clone())
                .unwrap_or_default(),
            kept: stored.is_some(),
            runs,
            id,
        }
    }

    #[must_use]
    pub fn admits(&self, task: &FarmTask) -> bool {
        if !self.kept {
            return false;
        }
        let named = task.origin_context.as_ref().is_some_and(|context| {
            ROUTINE_KEYS
                .iter()
                .any(|key| context.get(*key).and_then(|v| v.as_str()) == Some(self.id.as_str()))
        });
        named || self.runs.contains(&task.task_id)
    }
}

impl RunsDesk {
    pub fn show_routine(&mut self, routine: Option<RunsRoutine>, now: DateTime<Utc>) {
        self.panel.scope = if routine.is_some() {
            RunsScope::Routine
        } else {
            RunsScope::Every
        };
        self.panel.routine = routine.as_ref().map(|r| r.name.clone());
        self.routine = routine;
        self.list(now);
    }

    pub(super) fn list(&mut self, now: DateTime<Utc>) {
        let mut tasks: Vec<&FarmTask> = self.tasks.values().collect();
        tasks.sort_by_key(|task| std::cmp::Reverse(task.created_at.or(task.started_at)));
        let scoped = |task: &&FarmTask| match (self.panel.scope, &self.routine) {
            (RunsScope::Routine, Some(routine)) => routine.admits(task),
            _ => true,
        };
        let rows: Vec<_> = tasks
            .into_iter()
            .filter(scoped)
            .map(|task| row_of(task, now))
            .filter(|row| self.panel.filter.admits(row.state))
            .collect();
        self.panel.load = if rows.is_empty() {
            PageLoad::Empty
        } else {
            PageLoad::Ready
        };
        self.panel.runs = rows;
    }
}
