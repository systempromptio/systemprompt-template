//! The farm client over the fake farm: launching, reading, answering and
//! cancelling runs, the run events a watch reports, and how each farm error
//! reads.

use std::sync::Arc;

use chrono::{DateTime, TimeZone, Utc};
use serde_json::json;
use systemprompt::routines::model::{BackendId, RoutineRunState, RoutineRunTrigger};
use systemprompt_device_members::routines::farm::{
    FakeFarm, FarmClient, FarmError, FarmFault, FarmLaunch, FarmRefusalKind, FarmResultLink,
    FarmRunEventKind, FarmRunPhase, FarmRunWatch, FarmTask, FarmTaskState, FarmToolUse,
    FarmTranscriptMessage, FarmTranscriptPage, TaskListQuery, UnreachableCause, run_of,
    transcript_of,
};

const ROUTINE_CONTEXT: &str = "fixture_routine";

fn start() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0)
        .single()
        .expect("a valid time")
}

fn farm() -> (Arc<FakeFarm>, FarmClient) {
    let fake = Arc::new(FakeFarm::new(start()));
    (Arc::clone(&fake), FarmClient::new(fake))
}

fn prompt(text: &str) -> FarmLaunch {
    FarmLaunch {
        prompt: Some(text.to_owned()),
        origin_context: json!({ ROUTINE_CONTEXT: "daily-check" })
            .as_object()
            .cloned(),
        ..FarmLaunch::default()
    }
}

fn fault(code: &str, retryable: Option<bool>, details: &serde_json::Value) -> FarmFault {
    serde_json::from_value(json!({
        "code": code, "message": code, "retryable": retryable, "details": details
    }))
    .expect("a fault")
}

#[tokio::test]
async fn a_launched_task_is_listed_and_read_as_a_queued_run_of_its_routine() {
    let (_, client) = farm();
    let launched = client
        .launch(&prompt("Check the cluster\nthen report"))
        .await
        .expect("launched");
    let page = client
        .list_tasks(&TaskListQuery::default())
        .await
        .expect("listed");
    assert_eq!(page.items.len(), 1);
    let task = client.task(&launched.task_id).await.expect("read");
    assert_eq!(task.phase(), FarmRunPhase::Queued);
    let backend = BackendId::try_new("farm").expect("backend");
    let run = run_of(
        &task,
        &backend,
        None,
        RoutineRunTrigger::Manual,
        ROUTINE_CONTEXT,
    );
    assert_eq!(run.state, RoutineRunState::Queued);
    assert_eq!(run.title, "Check the cluster");
    assert_eq!(
        run.routine.map(|routine| routine.id.as_str().to_owned()),
        Some("daily-check".to_owned())
    );
}

#[tokio::test]
async fn a_question_is_answered_only_at_its_own_sequence() {
    let (fake, client) = farm();
    let id = client
        .launch(&prompt("deploy"))
        .await
        .expect("launched")
        .task_id;
    fake.ask(
        &id,
        "Push to production?",
        Some(vec!["yes".to_owned(), "no".to_owned()]),
    );
    let task = client.task(&id).await.expect("read");
    assert_eq!(task.phase(), FarmRunPhase::Asking);
    assert!(task.is_unread());
    let run = run_of(
        &task,
        &BackendId::try_new("farm").expect("backend"),
        None,
        RoutineRunTrigger::Manual,
        ROUTINE_CONTEXT,
    );
    assert_eq!(run.reason.as_deref(), Some("question"));
    assert_eq!(
        run.question.map(|question| question.id.as_str().to_owned()),
        Some("q-1".to_owned())
    );
    let stale = client.answer(&id, 7, "yes").await;
    assert!(matches!(
        stale,
        Err(FarmError::Refused {
            kind: FarmRefusalKind::Conflict,
            ..
        })
    ));
    client.answer(&id, 1, "yes").await.expect("answered");
    assert_eq!(
        client.task(&id).await.expect("read").phase(),
        FarmRunPhase::Running
    );
}

#[tokio::test]
async fn a_run_cancels_once_and_then_refuses() {
    let (_, client) = farm();
    let id = client
        .launch(&prompt("long job"))
        .await
        .expect("launched")
        .task_id;
    client.cancel(&id).await.expect("cancelled");
    assert_eq!(
        client.task(&id).await.expect("read").phase(),
        FarmRunPhase::Cancelled
    );
    let again = client.cancel(&id).await;
    assert!(
        matches!(again, Err(FarmError::Refused { ref code, kind: FarmRefusalKind::Conflict, .. }) if code == "task_not_cancellable")
    );
}

#[tokio::test]
async fn a_result_waits_for_the_run_to_end() {
    let (fake, client) = farm();
    let id = client
        .launch(&prompt("summary"))
        .await
        .expect("launched")
        .task_id;
    assert!(client.result(&id).await.is_err());
    fake.advance(&id, FarmTaskState::Succeeded);
    let result = client.result(&id).await.expect("a result");
    assert!(result.result.checked_url().is_some());
    client.mark_viewed(&id).await.expect("viewed");
    assert!(!client.task(&id).await.expect("read").is_unread());
}

#[test]
fn a_result_link_is_followed_only_over_https_or_on_this_computer() {
    let link = |url: &str| FarmResultLink {
        url: url.to_owned(),
    };
    assert!(link("https://store.example/r/1").checked_url().is_some());
    assert!(link("http://localhost:9000/r/1").checked_url().is_some());
    assert!(link("http://store.example/r/1").checked_url().is_none());
    assert!(
        link("https://user:secret@store.example/r/1")
            .checked_url()
            .is_none()
    );
}

#[tokio::test]
async fn the_transcript_reads_as_lines_with_each_tool() {
    let (fake, client) = farm();
    let id = client
        .launch(&prompt("work"))
        .await
        .expect("launched")
        .task_id;
    fake.say(
        &id,
        FarmTranscriptMessage {
            role: "assistant".to_owned(),
            text: "Done".to_owned(),
            tool_uses: Some(vec![FarmToolUse {
                name: Some("Bash".to_owned()),
                is_error: Some(true),
            }]),
        },
    );
    let page: FarmTranscriptPage = client.transcript(&id, None).await.expect("a page");
    assert!(page.complete);
    let task = client.task(&id).await.expect("read");
    let transcript = transcript_of(&[page], Some("ok".to_owned()), &task);
    assert_eq!(
        transcript.log.as_deref(),
        Some("assistant: Done\n  - Bash (error)")
    );
}

#[tokio::test]
async fn a_watch_reports_each_change_once() {
    let (fake, client) = farm();
    let mut watch = FarmRunWatch::new(start());
    let id = client
        .launch(&prompt("watched"))
        .await
        .expect("launched")
        .task_id;
    let first = watch.poll(&client).await.expect("polled");
    assert_eq!(
        first.iter().map(|event| event.kind).collect::<Vec<_>>(),
        [FarmRunEventKind::Started]
    );
    assert!(watch.poll(&client).await.expect("polled").is_empty());
    fake.ask(&id, "Go on?", None);
    assert_eq!(
        watch.poll(&client).await.expect("polled")[0].kind,
        FarmRunEventKind::Asked
    );
    fake.advance(&id, FarmTaskState::Succeeded);
    assert_eq!(
        watch.poll(&client).await.expect("polled")[0].kind,
        FarmRunEventKind::Finished
    );
}

#[tokio::test]
async fn every_failure_reads_as_one_of_four_outcomes() {
    let unpaid = FarmError::from_fault(&fault(
        "quota_exceeded",
        Some(true),
        &json!({ "limit": "max_schedules", "max": 5 }),
    ));
    assert!(
        matches!(unpaid, FarmError::Unpaid { ref limit, max: Some(5), .. } if limit.as_deref() == Some("max_schedules"))
    );
    assert!(matches!(
        FarmError::from_fault(&fault("farm_access_revoked", None, &json!(null))),
        FarmError::Revoked { .. }
    ));
    assert!(matches!(
        FarmError::from_fault(&fault("cluster_unavailable", Some(true), &json!(null))),
        FarmError::Unreachable {
            cause: UnreachableCause::Retryable { .. }
        }
    ));
    assert!(matches!(
        FarmError::from_fault(&fault("agent_not_found", None, &json!(null))),
        FarmError::Refused {
            kind: FarmRefusalKind::NotFound,
            ..
        }
    ));
    assert!(matches!(
        FarmError::from_fault(&fault("bad", None, &json!({ "field": "cron" }))),
        FarmError::Refused {
            kind: FarmRefusalKind::Invalid,
            field: Some(_),
            ..
        }
    ));
    let (fake, client) = farm();
    fake.set_offline(true);
    assert!(
        client
            .list_tasks(&TaskListQuery::default())
            .await
            .is_err_and(|error| error.is_unreachable())
    );
    fake.set_offline(false);
    fake.refuse(
        "farm_launch_task",
        fault("quota_exceeded", None, &json!(null)),
    );
    assert!(matches!(
        client.launch(&prompt("x")).await,
        Err(FarmError::Unpaid { .. })
    ));
}

#[tokio::test]
async fn a_credential_shaped_key_never_leaves() {
    let (fake, client) = farm();
    let launch = FarmLaunch {
        workspace:
            json!({ "repository": "https://git.example/a.git", "nested": [{ "Token": "x" }] })
                .as_object()
                .cloned(),
        ..prompt("clone")
    };
    assert!(matches!(
        client.launch(&launch).await,
        Err(FarmError::SecretArgument)
    ));
    assert!(fake.calls().is_empty());
}

#[test]
fn a_task_in_a_state_newer_than_the_client_round_trips() {
    let task: FarmTask = serde_json::from_value(json!({
        "task_id": "t-1", "state": "suspended", "updated_at": "2026-12-01T09:00:00Z"
    }))
    .expect("a task");
    assert_eq!(task.state, FarmTaskState::Other("suspended".to_owned()));
    assert_eq!(task.phase(), FarmRunPhase::Running);
    assert_eq!(
        serde_json::to_value(&task).expect("encoded")["state"],
        "suspended"
    );
}

#[tokio::test]
async fn a_finished_run_continues_in_its_own_session() {
    let (fake, client) = farm();
    let id = client
        .launch(&prompt("first"))
        .await
        .expect("launched")
        .task_id;
    let going = client.task(&id).await.expect("read");
    assert!(client.reply(&going, "and then?").await.is_err());
    fake.advance(&id, FarmTaskState::Succeeded);
    let parent = client.task(&id).await.expect("read");
    let next = client.reply(&parent, "and then?").await.expect("continued");
    let child = client.task(&next.task_id).await.expect("read");
    assert_eq!(child.prompt.as_deref(), Some("and then?"));
    assert_eq!(child.origin_context, parent.origin_context);
}
