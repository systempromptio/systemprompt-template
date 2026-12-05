//! A due local run opens a session with its routine's instructions, agent and
//! model, and the engine's events end it, fail it with its retry planned, ask
//! its question, and an occurrence that comes due while it runs is skipped.

use chrono::{TimeZone, Utc};
use systemprompt_harness::members::routines::contract::clock::MINUTE;
use systemprompt_harness::members::routines::contract::model::{
    RoutineConversation, RoutineRunState, RoutineRunTrigger,
};
use systemprompt_harness::members::routines::contract::store::RESTART;

use super::support::{Rig, daily, device};

fn at(day: u32, hour: u32, minute: u32) -> i64 {
    Utc.with_ymd_and_hms(2026, 3, day, hour, minute, 0)
        .single()
        .unwrap()
        .timestamp_millis()
}

#[tokio::test]
async fn a_due_routine_runs_and_finishes() {
    let rig = Rig::new();
    rig.create(daily(None), at(1, 9, 0)).await;
    let due = rig.handle.tick(&device(), at(2, 8, 1)).await.unwrap();
    assert_eq!(due.len(), 1);
    rig.runner.begin(rig.engine.as_ref(), &due[0]).await;
    let (session, start) = rig.engine.begun.lock().unwrap()[0].clone();
    assert_eq!(start.text, "Summarise.");
    assert_eq!(start.agent.as_deref(), Some("ops"));
    assert_eq!(start.model.as_deref(), Some("claude-opus"));
    let going = rig.run(&due[0].run).await;
    assert_eq!(going.state, RoutineRunState::Running);
    assert!(matches!(
        going.conversation,
        Some(RoutineConversation::Session { session: own, .. }) if own == session
    ));
    rig.runner.hear(&rig.engine.idle()).await;
    let ended = rig.run(&due[0].run).await;
    assert_eq!(ended.state, RoutineRunState::Ok);
    assert!(ended.finished.is_some());
    assert!(ended.prompt.is_none());
}

#[tokio::test]
async fn a_failing_run_records_its_failure_and_plans_its_retry() {
    let rig = Rig::new();
    let id = rig
        .create(
            daily(Some(serde_json::json!({ "attempts": 1, "minutes": 10 }))),
            at(1, 9, 0),
        )
        .await;
    let due = rig.handle.tick(&device(), at(2, 8, 1)).await.unwrap();
    rig.runner.begin(rig.engine.as_ref(), &due[0]).await;
    rig.runner
        .hear(&rig.engine.failed("the model is gone"))
        .await;
    let failed = rig.run(&due[0].run).await;
    assert_eq!(failed.state, RoutineRunState::Failed);
    assert_eq!(
        failed
            .failure
            .as_ref()
            .map(|failure| failure.message.as_str()),
        Some("the model is gone")
    );
    let store = rig.handle.routines().await;
    let retrying = store.routine(&id).unwrap().retrying.clone().unwrap();
    assert_eq!(retrying.attempt, 1);
    assert_eq!(retrying.due, failed.finished.unwrap() + 10 * MINUTE);
    let retried = rig.handle.tick(&device(), retrying.due).await.unwrap();
    assert_eq!(retried.len(), 1);
    assert_eq!(retried[0].planned.trigger, RoutineRunTrigger::Retry);
    rig.runner.begin(rig.engine.as_ref(), &retried[0]).await;
    rig.runner.hear(&rig.engine.failed("again")).await;
    let store = rig.handle.routines().await;
    assert!(
        store.routine(&id).unwrap().retrying.is_none(),
        "one attempt only"
    );
}

#[tokio::test]
async fn a_question_is_asked_and_answered() {
    let rig = Rig::new();
    rig.create(daily(None), at(1, 9, 0)).await;
    let due = rig.handle.tick(&device(), at(2, 8, 1)).await.unwrap();
    rig.runner.begin(rig.engine.as_ref(), &due[0]).await;
    rig.runner
        .hear(&rig.engine.asked("Restart the pod?", &["Yes", "No"]))
        .await;
    let asking = rig.run(&due[0].run).await;
    let question = asking.question.clone().unwrap();
    assert_eq!(question.text, "Restart the pod?");
    assert_eq!(question.choices, vec!["Yes".to_owned(), "No".to_owned()]);
    assert_eq!(asking.reason.as_deref(), Some("question"));
    rig.handle.answer_run(&due[0].run, "Yes").await.unwrap();
    let answered = rig.engine.answered.lock().unwrap().clone();
    assert_eq!(
        answered,
        vec![(question.id.as_str().to_owned(), "Yes".to_owned())]
    );
    let going = rig.run(&due[0].run).await;
    assert!(going.question.is_none());
    assert_eq!(going.state, RoutineRunState::Running);
}

#[tokio::test]
async fn an_occurrence_due_while_its_run_goes_is_skipped() {
    let rig = Rig::new();
    rig.create(daily(None), at(1, 9, 0)).await;
    let due = rig.handle.tick(&device(), at(2, 8, 1)).await.unwrap();
    rig.runner.begin(rig.engine.as_ref(), &due[0]).await;
    let next = rig.handle.tick(&device(), at(3, 8, 1)).await.unwrap();
    assert!(next.is_empty());
    let store = rig.handle.routines().await;
    let skipped = store
        .runs
        .iter()
        .find(|run| run.state == RoutineRunState::Skipped)
        .unwrap();
    assert_eq!(skipped.reason.as_deref(), Some("overlap"));
    assert_eq!(skipped.due, Some(at(3, 8, 0)));
}

#[tokio::test]
async fn a_run_a_closed_app_left_going_is_settled_as_cut() {
    let rig = Rig::new();
    rig.create(daily(None), at(1, 9, 0)).await;
    let due = rig.handle.tick(&device(), at(2, 8, 1)).await.unwrap();
    rig.runner.begin(rig.engine.as_ref(), &due[0]).await;
    let session = rig.engine.session();
    rig.engine.live.lock().unwrap().clear();
    rig.runner.settle(rig.engine.as_ref(), at(2, 9, 0)).await;
    let cut = rig.run(&due[0].run).await;
    assert_eq!(cut.state, RoutineRunState::Failed);
    assert_eq!(cut.reason.as_deref(), Some(RESTART));
    assert!(session.as_str().starts_with("ses_"));
}

#[tokio::test]
async fn a_stopped_run_is_cancelled() {
    let rig = Rig::new();
    rig.create(daily(None), at(1, 9, 0)).await;
    let due = rig.handle.tick(&device(), at(2, 8, 1)).await.unwrap();
    rig.runner.begin(rig.engine.as_ref(), &due[0]).await;
    rig.handle
        .cancel_run(&due[0].run, at(2, 8, 5))
        .await
        .unwrap();
    let cancelled = rig.run(&due[0].run).await;
    assert_eq!(cancelled.state, RoutineRunState::Cancelled);
    assert!(rig.engine.live.lock().unwrap().is_empty());
}
