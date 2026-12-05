use serde_json::{Value, json};
use systemprompt_harness::client::screen::transcript::{
    Outcome, Phase, TodoLine, TodoProgress, ToolKind, child_session, exit_code, output, summarize,
    todo_progress, todos, truncate,
};
use systemprompt_models::session::run::denied;
use systemprompt_models::session::{TodoStatus, ToolState};

use super::support::{TestResult, id};

fn completed(input: Value, metadata: Value) -> TestResult<ToolState> {
    let Value::Object(metadata) = metadata else {
        return Err("metadata must be an object".into());
    };
    Ok(ToolState::Completed {
        input,
        output: "done".to_owned(),
        title: "title".to_owned(),
        metadata,
        attachments: Vec::new(),
        started: 1_000,
        ended: 1_420,
    })
}

fn failed(error: &str, metadata: &Value) -> TestResult<ToolState> {
    let state = json!({ "status": "error", "input": {}, "error": error, "metadata": metadata, "started": 1, "ended": 2 });
    Ok(serde_json::from_value(state)?)
}

fn outcome(state: &ToolState) -> TestResult<Outcome> {
    match summarize("shell", state).phase {
        Phase::Failed(outcome) => Ok(outcome),
        other => Err(format!("expected a failed phase, got {other:?}").into()),
    }
}

#[test]
fn shell_rows_show_the_first_line_of_the_command() -> TestResult {
    let state = completed(
        json!({ "command": "cargo build\ncargo test" }),
        json!({ "exit_code": 0 }),
    )?;
    let summary = summarize("shell", &state);
    assert_eq!(summary.kind, ToolKind::Shell);
    assert_eq!(summary.subject.as_deref(), Some("cargo build"));
    assert_eq!(summary.duration_ms, Some(420));
    assert_eq!(summary.phase, Phase::Done);
    assert_eq!(exit_code(&state), Some(0));
    Ok(())
}

#[test]
fn patch_rows_list_the_files_from_metadata() -> TestResult {
    let state = completed(
        json!({ "patch": "x" }),
        json!({ "files": ["a.rs", "b.rs"] }),
    )?;
    assert_eq!(
        summarize("patch", &state).subject.as_deref(),
        Some("a.rs, b.rs")
    );
    Ok(())
}

#[test]
fn unknown_tools_are_external() {
    let state = ToolState::Pending { input: json!({}) };
    let summary = summarize("mcp_search", &state);
    assert_eq!(summary.kind, ToolKind::External);
    assert_eq!(summary.phase, Phase::Pending);
    assert!(summary.subject.is_none());
}

#[test]
fn policy_denials_keep_their_reason() -> TestResult {
    let state = failed(
        "blocked",
        &json!({ denied::KEY: denied::POLICY, denied::REASON: "no network" }),
    )?;
    assert_eq!(
        outcome(&state)?,
        Outcome::PolicyDenied("no network".to_owned())
    );
    Ok(())
}

#[test]
fn rejections_keep_the_feedback() -> TestResult {
    let with = failed(
        "declined",
        &json!({ denied::KEY: denied::REJECTED, denied::FEEDBACK: "use tabs" }),
    )?;
    assert_eq!(
        outcome(&with)?,
        Outcome::Rejected(Some("use tabs".to_owned()))
    );
    let without = failed("declined", &json!({ denied::KEY: denied::REJECTED }))?;
    assert_eq!(outcome(&without)?, Outcome::Rejected(None));
    Ok(())
}

#[test]
fn rule_denials_show_the_reason_or_the_error() -> TestResult {
    let bare = failed(
        "a rule denies shell\nmore",
        &json!({ denied::KEY: denied::RULE }),
    )?;
    assert_eq!(
        outcome(&bare)?,
        Outcome::RuleDenied("a rule denies shell".to_owned())
    );
    let reasoned = failed(
        "denied",
        &json!({ denied::KEY: denied::RULE, denied::REASON: "no shell here" }),
    )?;
    assert_eq!(
        outcome(&reasoned)?,
        Outcome::RuleDenied("no shell here".to_owned())
    );
    Ok(())
}

#[test]
fn aborts_carry_the_marker_and_unmarked_errors_are_failures() -> TestResult {
    let aborted = systemprompt_engine::tools::ToolError::Aborted.to_string();
    assert_eq!(
        outcome(&failed(&aborted, &json!({ denied::KEY: denied::ABORTED }))?)?,
        Outcome::Aborted
    );
    assert_eq!(
        outcome(&failed(&aborted, &json!({}))?)?,
        Outcome::Error(aborted.clone())
    );
    assert_eq!(
        outcome(&failed(" file not found ", &json!({}))?)?,
        Outcome::Error("file not found".to_owned())
    );
    let looks_denied = failed("Denied by policy: Reason: none", &json!({}))?;
    assert_eq!(
        outcome(&looks_denied)?,
        Outcome::Error("Denied by policy: Reason: none".to_owned())
    );
    Ok(())
}

#[test]
fn todos_are_read_from_metadata() -> TestResult {
    let state = completed(
        json!({}),
        json!({ "todos": [
            { "content": "write tests", "status": "completed" },
            { "content": "ship", "status": "in_progress" },
            { "content": "broken", "status": "unknown" }
        ] }),
    )?;
    let lines = todos(&state);
    assert_eq!(lines.len(), 2);
    assert_eq!(
        lines[1],
        TodoLine {
            content: "ship".to_owned(),
            status: TodoProgress::InProgress
        }
    );
    Ok(())
}

#[test]
fn long_subjects_are_truncated() {
    let long = "x".repeat(300);
    let cut = truncate(&long, 10);
    assert_eq!(cut.chars().count(), 11);
    assert!(cut.ends_with('…'));
    assert_eq!(truncate("short", 10), "short");
}

#[test]
fn a_running_call_shows_its_streamed_output_and_child_session() -> TestResult {
    let state: ToolState = serde_json::from_value(json!({
        "status": "running",
        "input": { "description": "look around" },
        "title": "Exploring",
        "metadata": { "output": "partial", "session_id": id(7).to_string() },
        "started": 1
    }))?;
    let summary = summarize("task", &state);
    assert_eq!(summary.kind, ToolKind::Task);
    assert_eq!(summary.phase, Phase::Running);
    assert_eq!(summary.title.as_deref(), Some("Exploring"));
    assert_eq!(summary.subject.as_deref(), Some("look around"));
    assert_eq!(output(&state), Some("partial"));
    assert_eq!(child_session(&state), Some(id(7)));
    assert!(ToolKind::of("edit").writes_files());
    assert!(!ToolKind::Shell.writes_files());
    Ok(())
}

#[test]
fn every_stored_todo_status_has_its_progress() {
    assert_eq!(todo_progress(TodoStatus::Pending), TodoProgress::Pending);
    assert_eq!(
        todo_progress(TodoStatus::InProgress),
        TodoProgress::InProgress
    );
    assert_eq!(
        todo_progress(TodoStatus::Completed),
        TodoProgress::Completed
    );
    assert_eq!(
        todo_progress(TodoStatus::Cancelled),
        TodoProgress::Cancelled
    );
}
