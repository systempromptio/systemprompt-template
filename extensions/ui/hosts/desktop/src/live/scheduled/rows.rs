//! The local store read as the Scheduled views draw it: a row per routine
//! with its last and next run, and the detail of one.

use systemprompt_routines::clock::{finished, next_run};
use systemprompt_routines::credentials::credential_refs;
use systemprompt_routines::model::{RoutineInstructions, RoutineRunState as CoreRun};
use systemprompt_routines::store::{StoredRoutine, StoredRoutines, StoredRun};
use systemprompt_ui_sections::scheduled::RoutineFacts;
use systemprompt_ui_views::components::locale::{Catalogue, Elapsed, Locale};
use systemprompt_ui_views::scheduled::model::{
    CronSchedule, LastRun, RoutinePlace, RoutineRow, RoutineRunState, RoutineState, RunSummary,
    Until,
};
use systemprompt_ui_views::transcript::RowRef;

use super::ScheduledSource;
use super::convert::{CLOUD, LOCATION};
use super::words::ScheduledHostWords as W;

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

fn state_of(stored: &StoredRoutine) -> RoutineState {
    let enabled = stored.definition.enabled;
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
fn elsewhere(source: &ScheduledSource, stored: &StoredRoutine) -> bool {
    if place(stored) != RoutinePlace::Local {
        return false;
    }
    match &stored.owner {
        None => false,
        Some(None) => true,
        Some(Some(owner)) => source
            .here
            .as_ref()
            .is_none_or(|here| here.device != owner.device),
    }
}

fn row(
    source: &ScheduledSource,
    store: &StoredRoutines,
    stored: &StoredRoutine,
    locale: Locale,
) -> RoutineRow {
    let now = source.now;
    let runs = runs_of(store, stored);
    let latest = runs.first();
    let state = state_of(stored);
    let mut definition = stored.definition.clone();
    definition.enabled = matches!(state, RoutineState::Active);
    RoutineRow {
        id: RowRef(stored.id.to_string()),
        name: stored.definition.name.clone(),
        owner: owner(stored, locale),
        mine: stored.owner.as_ref().is_none_or(Option::is_some),
        shared: stored.account.is_some(),
        place: place(stored),
        state,
        schedule: stored.definition.schedule.as_ref().map(|s| CronSchedule {
            cron: s.cron.clone(),
            zone: s.timezone.clone(),
        }),
        last: latest.map(|run| LastRun {
            state: Some(run_state(run.state)),
            ago: Elapsed::from_seconds(seconds(ran_at(run), now)),
        }),
        next: next_run(&definition, now).map(|at| Until::from_seconds(seconds(now, at))),
        failures: 0,
        unread: latest.is_some_and(|run| run.state.finished() && !run.viewed),
        elsewhere: elsewhere(source, stored),
    }
}

// Why: every routine the store holds as the section's rows; what a change
// in flight draws ahead is the section's to add.
#[must_use]
pub(super) fn rows(source: &ScheduledSource, locale: Locale) -> Vec<RoutineRow> {
    let Some(store) = &source.store else {
        return Vec::new();
    };
    store
        .routines
        .iter()
        .map(|stored| row(source, store, stored, locale))
        .collect()
}

// Why: what the detail of one routine reads beyond its row.
#[must_use]
pub(super) fn facts(source: &ScheduledSource, id: &RowRef) -> Option<RoutineFacts> {
    let store = source.store.as_ref()?;
    let stored = source.stored(id)?;
    let now = source.now;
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
    Some(RoutineFacts {
        id: id.clone(),
        prompt: instructions_text(&definition.instructions),
        agent: definition.agent.clone().unwrap_or_default(),
        model: definition.model.clone().unwrap_or_default(),
        credentials: credential_refs(definition)
            .into_iter()
            .map(|r| r.name.as_str().to_owned())
            .collect(),
        runs,
        history: Vec::new(),
    })
}
