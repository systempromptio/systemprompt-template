//! The local store read as the Scheduled views draw it: a row per routine
//! with its last and next run, and the detail of one.

use systemprompt_routines::clock::{finished, next_run};
use systemprompt_routines::credentials::credential_refs;
use systemprompt_routines::model::{RoutineInstructions, RoutineRunState as CoreRun};
use systemprompt_routines::store::{StoredRoutine, StoredRoutines, StoredRun};
use systemprompt_ui_views::components::locale::{Catalogue, Elapsed, Locale};
use systemprompt_ui_views::scheduled::model::{
    CronSchedule, LastRun, RoutinePlace, RoutineRow, RoutineRunState, RoutineState, RunSummary,
    ScheduledDetail, ScheduledLoad, Until,
};
use systemprompt_ui_views::transcript::RowRef;

use super::convert::{CLOUD, LOCATION};
use super::words::ScheduledHostWords as W;
use super::{ScheduledPending, ScheduledState};

const RECENT: usize = 5;

const fn run_state(state: CoreRun) -> RoutineRunState {
    match state {
        CoreRun::Queued => RoutineRunState::Queued,
        CoreRun::Running => RoutineRunState::Running,
        CoreRun::Ok => RoutineRunState::Ok,
        CoreRun::Late => RoutineRunState::Late,
        CoreRun::Failed => RoutineRunState::Failed,
        CoreRun::Blocked => RoutineRunState::Blocked,
        CoreRun::Missed => RoutineRunState::Missed,
        CoreRun::Skipped => RoutineRunState::Skipped,
        CoreRun::Cancelled => RoutineRunState::Cancelled,
    }
}

fn seconds(from: i64, to: i64) -> u64 {
    u64::try_from(to.saturating_sub(from) / 1000).unwrap_or(0)
}

fn ran_at(run: &StoredRun) -> i64 {
    run.finished.or(run.started).or(run.due).unwrap_or(0)
}

// Why: newest first, so a task reads as unread or failed by its latest run
// whatever order the store keeps (DynWork patch 11, `finishedBy`).
fn runs_of<'a>(store: &'a StoredRoutines, routine: &StoredRoutine) -> Vec<&'a StoredRun> {
    let mut runs: Vec<&StoredRun> = store
        .runs
        .iter()
        .filter(|run| run.routine == routine.id)
        .collect();
    runs.sort_by_key(|run| std::cmp::Reverse(ran_at(run)));
    runs
}

#[must_use]
pub(super) fn instructions_text(instructions: &RoutineInstructions) -> String {
    match instructions {
        RoutineInstructions::Prompt { text } => text.clone(),
        RoutineInstructions::Skill { skill, text } => text.clone().unwrap_or_else(|| skill.clone()),
        RoutineInstructions::Agent { input, .. } => input.clone(),
        RoutineInstructions::Command { command } => command.clone(),
    }
}

fn state_of(stored: &StoredRoutine, pending: Option<&ScheduledPending>) -> RoutineState {
    let enabled = match pending {
        Some(ScheduledPending::Enabled(on)) => *on,
        _ => stored.definition.enabled,
    };
    if stored.conflict.is_some() || stored.reason.is_some() {
        RoutineState::Error
    } else if finished(stored) {
        RoutineState::Finished
    } else if enabled {
        RoutineState::Active
    } else {
        RoutineState::Paused
    }
}

fn owner(stored: &StoredRoutine, locale: Locale) -> String {
    match &stored.owner {
        Some(Some(device)) => device.name.clone(),
        _ => W::ThisComputer.text(locale).to_owned(),
    }
}

#[must_use]
pub(super) fn place(stored: &StoredRoutine) -> RoutinePlace {
    if stored.definition.option_str(LOCATION) == Some(CLOUD) {
        RoutinePlace::Cloud
    } else {
        RoutinePlace::Local
    }
}

// Why: DynWork offers Move to this computer on a local task another device
// runs, or none does.
fn elsewhere(state: &ScheduledState, stored: &StoredRoutine) -> bool {
    if place(stored) != RoutinePlace::Local {
        return false;
    }
    match &stored.owner {
        None => false,
        Some(None) => true,
        Some(Some(owner)) => state
            .here
            .as_ref()
            .is_none_or(|here| here.device != owner.device),
    }
}

fn row(state: &ScheduledState, store: &StoredRoutines, stored: &StoredRoutine) -> RoutineRow {
    let now = state.now;
    let pending = state.pending_of(&stored.id);
    let runs = runs_of(store, stored);
    let latest = runs.first();
    let enabled = matches!(state_of(stored, pending), RoutineState::Active);
    let mut definition = stored.definition.clone();
    definition.enabled = enabled;
    RoutineRow {
        id: RowRef(stored.id.to_string()),
        name: stored.definition.name.clone(),
        owner: owner(stored, state.locale),
        mine: stored.owner.as_ref().is_none_or(Option::is_some),
        shared: stored.account.is_some(),
        place: place(stored),
        state: state_of(stored, pending),
        schedule: stored.definition.schedule.as_ref().map(|s| CronSchedule {
            cron: s.cron.clone(),
            zone: s.timezone.clone(),
        }),
        last: latest.map(|run| LastRun {
            state: run_state(run.state),
            ago: Elapsed::from_seconds(seconds(ran_at(run), now)),
        }),
        next: next_run(&definition, now).map(|at| Until::from_seconds(seconds(now, at))),
        unread: latest.is_some_and(|run| run.state.finished() && !run.viewed),
        elsewhere: elsewhere(state, stored),
    }
}

impl ScheduledState {
    // Why: the routines the store holds, less those a delete has taken off
    // the page while it goes out.
    #[must_use]
    pub fn rows(&self) -> Vec<RoutineRow> {
        let Some(store) = &self.store else {
            return Vec::new();
        };
        store
            .routines
            .iter()
            .filter(|stored| {
                !matches!(self.pending_of(&stored.id), Some(ScheduledPending::Removed))
            })
            .map(|stored| row(self, store, stored))
            .collect()
    }

    #[must_use]
    pub fn detail_of(&self, id: &RowRef, load: ScheduledLoad) -> Option<ScheduledDetail> {
        let store = self.store.as_ref()?;
        let stored = self.stored(id)?;
        let now = self.now;
        let runs = runs_of(store, stored)
            .into_iter()
            .take(RECENT)
            .map(|run| RunSummary {
                id: RowRef(run.id.to_string()),
                state: run_state(run.state),
                ago: Elapsed::from_seconds(seconds(ran_at(run), now)),
                minutes: run
                    .started
                    .zip(run.finished)
                    .map(|(from, to)| seconds(from, to) / 60),
            })
            .collect();
        let definition = &stored.definition;
        Some(ScheduledDetail {
            locale: self.locale,
            load,
            routine: row(self, store, stored),
            prompt: instructions_text(&definition.instructions),
            agent: definition.agent.clone().unwrap_or_default(),
            model: definition.model.clone().unwrap_or_default(),
            credentials: credential_refs(definition)
                .into_iter()
                .map(|r| r.name.as_str().to_owned())
                .collect(),
            runs,
            history: Vec::new(),
            confirm: self.confirm.is_some(),
            busy: self.launching.as_ref() == Some(&stored.id),
        })
    }
}
