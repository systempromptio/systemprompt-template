//! A scheduled run that ended, joined to the window: the poll's finished
//! run raises a toast naming it and Open shows it in the viewer; a run read
//! elsewhere or stopped raises none; entering a task's runs opens its newest
//! unread run.

use std::collections::BTreeSet;

use chrono::{TimeZone, Utc};
use serde_json::json;
use systemprompt_device_members::routines::farm::{FarmRunEvent, FarmRunEventKind, FarmTask};
use systemprompt_routines::model::{RoutineId, RunId};
use systemprompt_ui_views::transcript::RowRef;

use super::super::scheduled::ScheduledPage;
use super::super::scheduled::desks::{self, DesksEffect, DesksEvent};
use super::super::scheduled::runs::{self, RunsDesk, RunsEffect, RunsEvent, RunsRoutine};
use super::super::toasts::{self, ToastSubject};
use super::super::{Effect, LiveApp};
use super::signed_in;

fn task(id: &str, state: &str, viewed: bool, at: i64) -> FarmTask {
    let created = Utc
        .timestamp_opt(at, 0)
        .single()
        .unwrap_or_else(|| panic!("a fixed instant"));
    serde_json::from_value(json!({
        "task_id": id,
        "state": state,
        "prompt": "Summarise the inbox",
        "viewed": viewed,
        "created_at": created,
        "origin_context": { "routineName": "Morning digest", "routineId": "rtn_digest" },
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn finished(task: FarmTask) -> DesksEvent {
    DesksEvent::Runs(RunsEvent::Polled(Ok(vec![FarmRunEvent {
        kind: FarmRunEventKind::Finished,
        task,
    }])))
}

fn run_id(text: &str) -> RunId {
    RunId::try_new(text).unwrap_or_else(|e| panic!("{e}"))
}

// Why: a signed-in window not on Scheduled, as one a run ends behind.
fn elsewhere() -> LiveApp {
    signed_in()
}

#[test]
fn a_finished_run_raises_a_notice_naming_it_and_open_shows_it_in_the_viewer() {
    let mut app = elsewhere();
    desks::on_event(&mut app, finished(task("run_n1", "succeeded", false, 1)));
    let toast =
        app.toasts
            .queue
            .shown()
            .iter()
            .find(|q| {
                q.spec.description.as_deref().is_some_and(|d| {
                    d.contains("Morning digest") && d.contains("Summarise the inbox")
                })
            })
            .map_or_else(|| panic!("a toast names the run"), |q| q.id);
    assert_eq!(
        app.toasts.subject(toast),
        Some(&ToastSubject::ScheduledRun(RowRef("run_n1".to_owned())))
    );
    app.take_effects();
    toasts::open(&mut app, toast);
    assert!(super::super::scheduled::is_open(&app), "Scheduled is shown");
    assert_eq!(app.scheduled.page, ScheduledPage::Run);
    assert_eq!(app.desks.runs.open, Some(run_id("run_n1")));
    let reads = app.take_effects().into_iter().any(|effect| {
        matches!(effect, Effect::Desks(DesksEffect::Runs(RunsEffect::Read(id))) if id == run_id("run_n1"))
    });
    assert!(reads, "the viewer reads the run");
}

#[test]
fn a_failed_run_raises_a_notice_too() {
    let mut app = elsewhere();
    desks::on_event(&mut app, finished(task("run_f1", "failed", false, 1)));
    assert_eq!(app.toasts.queue.shown().len(), 1);
}

#[test]
fn a_run_read_elsewhere_or_stopped_raises_none() {
    let mut app = elsewhere();
    desks::on_event(&mut app, finished(task("run_seen", "succeeded", true, 1)));
    desks::on_event(&mut app, finished(task("run_stop", "cancelled", false, 2)));
    assert_eq!(app.toasts.queue.shown().len(), 0);
}

#[test]
fn entering_a_task_opens_its_newest_unread_run() {
    let mut desk = RunsDesk::default();
    for task in [
        task("run_old", "succeeded", false, 1),
        task("run_new", "failed", false, 5),
        task("run_read", "succeeded", true, 9),
    ] {
        desk.tasks.insert(task.task_id.clone(), task);
    }
    assert_eq!(runs::entry(&desk), None, "no task named, the panel lands");
    desk.routine = Some(RunsRoutine {
        id: RoutineId::try_new("rtn_digest").unwrap_or_else(|e| panic!("{e}")),
        name: "Morning digest".to_owned(),
        runs: BTreeSet::new(),
        kept: true,
    });
    assert_eq!(runs::entry(&desk), Some(RowRef("run_new".to_owned())));
}
