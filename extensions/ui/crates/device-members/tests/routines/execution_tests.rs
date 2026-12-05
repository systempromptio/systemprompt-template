//! The run executor: a local start reports its question and its end with the
//! last text, answers and stops reach the engine, a farm start carries its
//! origin and ends with the result text, a finished task resumes, and each
//! place without its means refuses with its reason.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chrono::{TimeZone, Utc};
use systemprompt_harness::members::routines::contract::farm::{
    FakeFarm, FarmClient, FarmTaskState,
};
use systemprompt_harness::members::routines::contract::model::{QuestionId, RoutineRunState};
use systemprompt_harness::members::routines::{
    ExecError, ExecOrigin, ExecRef, ExecStart, ExecUpdate, RoutinesExecutor, RoutinesExtension,
    RunEngine, RunExecutor, RunPlace,
};
use tokio::sync::broadcast;

use super::context::{context, provide};
use super::support::Rig;

const POLL: Duration = Duration::from_millis(10);

pub(crate) fn start_at(place: RunPlace) -> ExecStart {
    ExecStart {
        place,
        directory: PathBuf::from("."),
        text: "Do the phase.".to_owned(),
        agent: None,
        model: Some("claude-opus".to_owned()),
        title: "Phase one".to_owned(),
        origin: None,
        resume: None,
    }
}

pub(crate) async fn next(updates: &mut broadcast::Receiver<ExecUpdate>) -> ExecUpdate {
    tokio::time::timeout(Duration::from_secs(5), updates.recv())
        .await
        .unwrap()
        .unwrap()
}

fn farm_rig() -> (Rig, Arc<FakeFarm>, RoutinesExecutor) {
    let rig = Rig::new();
    let fake = Arc::new(FakeFarm::new(
        Utc.with_ymd_and_hms(2026, 3, 1, 9, 0, 0).single().unwrap(),
    ));
    let executor = RoutinesExecutor::new(rig.handle.clone())
        .with_farm(FarmClient::new(fake.clone()))
        .with_poll(POLL);
    (rig, fake, executor)
}

#[tokio::test]
async fn a_local_start_asks_then_ends_with_the_last_text() {
    let rig = Rig::new();
    let executor = rig.handle.executor();
    let mut updates = executor.updates();
    executor.available(RunPlace::Local).await.unwrap();
    let run = executor.start(start_at(RunPlace::Local)).await.unwrap();
    let (session, begun) = rig.engine.begun.lock().unwrap()[0].clone();
    assert_eq!(run, ExecRef::Local(rig.engine.session()));
    assert_eq!(session, rig.engine.session().to_string());
    assert_eq!(begun.text, "Do the phase.");
    assert_eq!(begun.model.as_deref(), Some("claude-opus"));
    rig.engine
        .emit(rig.engine.asked("Which branch?", &["main", "next"]));
    let ExecUpdate::Asked {
        run: asked,
        question,
    } = next(&mut updates).await
    else {
        panic!("a question first");
    };
    assert_eq!(asked, run);
    assert_eq!(question.text, "Which branch?");
    assert_eq!(question.choices, vec!["main".to_owned(), "next".to_owned()]);
    executor.answer(&run, &question.id, "next").await.unwrap();
    assert_eq!(
        rig.engine.answered.lock().unwrap()[0],
        (question.id.as_str().to_owned(), "next".to_owned())
    );
    *rig.engine.last.lock().unwrap() = Some("PHASE COMPLETE".to_owned());
    rig.engine.emit(rig.engine.idle());
    assert_eq!(
        next(&mut updates).await,
        ExecUpdate::Ended {
            run,
            state: RoutineRunState::Ok,
            text: Some("PHASE COMPLETE".to_owned()),
            failure: None,
        }
    );
}

#[tokio::test]
async fn a_local_stop_reaches_the_engine() {
    let rig = Rig::new();
    let executor = rig.handle.executor();
    let run = executor.start(start_at(RunPlace::Local)).await.unwrap();
    assert!(rig.engine.going(rig.engine.session().as_str()));
    executor.stop(&run).await.unwrap();
    assert!(!rig.engine.going(rig.engine.session().as_str()));
}

#[tokio::test]
async fn a_farm_start_carries_its_origin_and_ends_with_the_result() {
    let (_rig, fake, executor) = farm_rig();
    let mut updates = executor.updates();
    executor.available(RunPlace::Farm).await.unwrap();
    let mut start = start_at(RunPlace::Farm);
    start.origin = Some(ExecOrigin {
        plan: "plan-1".to_owned(),
        phase: Some("02".to_owned()),
    });
    let run = executor.start(start).await.unwrap();
    let ExecRef::Farm(task) = run.clone() else {
        panic!("a farm task");
    };
    let client = FarmClient::new(fake.clone());
    let launched = client.task(&task).await.unwrap();
    let origin = launched.origin_context.unwrap();
    assert_eq!(origin["fixture_plan"], "plan-1");
    assert_eq!(origin["phase"], "02");
    assert_eq!(origin.len(), 2);
    fake.advance(&task, FarmTaskState::Running);
    fake.ask(&task, "Ship it?", Some(vec!["yes".to_owned()]));
    let ExecUpdate::Asked { question, .. } = next(&mut updates).await else {
        panic!("a question first");
    };
    executor.answer(&run, &question.id, "yes").await.unwrap();
    assert!(fake.calls().contains(&"farm_answer_task"));
    fake.advance(&task, FarmTaskState::Succeeded);
    assert_eq!(
        next(&mut updates).await,
        ExecUpdate::Ended {
            run,
            state: RoutineRunState::Ok,
            text: Some(format!("{} finished", task.as_str())),
            failure: None,
        }
    );
}

#[tokio::test]
async fn a_finished_farm_task_resumes_and_a_stop_cancels() {
    let (_rig, fake, executor) = farm_rig();
    let first = executor.start(start_at(RunPlace::Farm)).await.unwrap();
    let ExecRef::Farm(task) = first.clone() else {
        panic!("a farm task");
    };
    fake.advance(&task, FarmTaskState::Succeeded);
    let mut again = start_at(RunPlace::Farm);
    again.text = "Fix the review.".to_owned();
    again.resume = Some(first);
    let resumed = executor.start(again).await.unwrap();
    let ExecRef::Farm(child) = resumed.clone() else {
        panic!("a farm task");
    };
    assert_ne!(child, task);
    let read = FarmClient::new(fake.clone()).task(&child).await.unwrap();
    assert_eq!(read.prompt.as_deref(), Some("Fix the review."));
    executor.stop(&resumed).await.unwrap();
    assert!(fake.calls().contains(&"farm_cancel_task"));
}

#[tokio::test]
async fn each_place_without_its_means_refuses_with_its_reason() {
    let root = tempfile::tempdir().unwrap();
    let extension = Arc::new(RoutinesExtension::default());
    provide(&extension, &context(root.path()));
    let executor = extension.handle().executor();
    assert!(matches!(
        executor.available(RunPlace::Local).await,
        Err(ExecError::NoEngine)
    ));
    assert!(matches!(
        executor.start(start_at(RunPlace::Local)).await,
        Err(ExecError::NoEngine)
    ));
    assert!(matches!(
        executor.available(RunPlace::Farm).await,
        Err(ExecError::Withheld)
    ));
    assert!(matches!(
        executor.available(RunPlace::Remote).await,
        Err(ExecError::Withheld)
    ));
    let question = QuestionId::try_new("q-1").unwrap();
    let farm = ExecRef::Farm(
        systemprompt_harness::members::routines::contract::model::RunId::try_new("task-1").unwrap(),
    );
    assert!(matches!(
        executor.answer(&farm, &question, "yes").await,
        Err(ExecError::Withheld)
    ));
}

#[tokio::test]
async fn a_resume_naming_another_place_is_refused() {
    let rig = Rig::new();
    let executor = rig.handle.executor();
    let mut start = start_at(RunPlace::Local);
    start.resume = Some(ExecRef::Farm(
        systemprompt_harness::members::routines::contract::model::RunId::try_new("task-1").unwrap(),
    ));
    assert!(matches!(
        executor.start(start).await,
        Err(ExecError::WrongPlace)
    ));
}
