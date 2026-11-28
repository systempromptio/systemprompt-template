//! The subagent sessions a transcript follows from its task rows, and the
//! progress each one reports.

use serde_json::json;
use systemprompt_engine::store::{Change, SessionId};
use systemprompt_harness_views::transcript::children::{ChildProgress, Children};
use systemprompt_harness_views::transcript::tool_info::summarize;

use super::fixtures::{assistant, call, done, reasoning, running, tool, user};
use crate::TestResult;

#[test]
fn a_child_named_by_a_task_call_is_watched_once_and_starts_with_no_steps() -> TestResult {
    let child = SessionId::mint(&crate::IDS);
    let task = running(json!({ "agent": "general", "description": "Read the docs" }))?;
    assert_eq!(
        summarize("task", &task).subject.as_deref(),
        Some("Read the docs")
    );

    let mut children = Children::default();
    assert_eq!(children.progress(&child), None);
    assert!(children.watch(&child));
    assert!(!children.watch(&child));
    assert_eq!(children.progress(&child), Some(ChildProgress::default()));
    Ok(())
}

#[test]
fn changes_of_an_unwatched_session_are_dropped_and_a_watched_one_counts_in_order() -> TestResult {
    let child = SessionId::mint(&crate::IDS);
    let stranger = SessionId::mint(&crate::IDS);
    let mut children = Children::default();
    assert!(children.watch(&child));

    let prompt = user(&stranger);
    let reply = assistant(&stranger, &prompt.id);
    let far = tool(
        &stranger,
        &reply.id,
        "read",
        running(json!({ "path": "far.rs" }))?,
    )?;
    assert!(!children.apply(&Change::PartUpdated(far)));
    assert_eq!(children.progress(&stranger), None);

    let prompt = user(&child);
    let reply = assistant(&child, &prompt.id);
    let thought = reasoning(&child, &reply.id, "Where to look");
    let first = tool(
        &child,
        &reply.id,
        "read",
        done(json!({ "path": "a.rs" }), "", json!({}))?,
    )?;
    let second = tool(
        &child,
        &reply.id,
        "grep",
        running(json!({ "pattern": "TODO" }))?,
    )?;
    assert!(!children.apply(&Change::PartUpdated(thought)));
    assert!(children.apply(&Change::PartUpdated(first)));
    assert!(children.apply(&Change::PartUpdated(second)));
    let progress = children.progress(&child).ok_or("a watched child")?;
    assert_eq!(progress.steps, 2);
    assert_eq!(progress.current.as_deref(), Some("grep TODO"));
    Ok(())
}

#[test]
fn a_childs_progress_names_its_running_step_and_then_its_last_one() -> TestResult {
    let child = SessionId::mint(&crate::IDS);
    let prompt = user(&child);
    let reply = assistant(&child, &prompt.id);
    let mut children = Children::default();
    assert!(children.watch(&child));

    let command = json!({ "command": "cargo test" });
    let live = tool(&child, &reply.id, "shell", running(command.clone())?)?;
    assert!(children.apply(&Change::PartUpdated(live.clone())));
    assert!(!children.apply(&Change::PartUpdated(live.clone())));
    let progress = children.progress(&child).ok_or("a watched child")?;
    assert_eq!(progress.steps, 1);
    assert_eq!(progress.current.as_deref(), Some("shell cargo test"));

    let mut ended = live;
    ended.body = call("shell", done(command, "ok", json!({ "exit_code": 0 }))?)?;
    assert!(children.apply(&Change::PartUpdated(ended)));
    let progress = children.progress(&child).ok_or("a watched child")?;
    assert_eq!(progress.steps, 1);
    assert_eq!(progress.current.as_deref(), Some("shell cargo test"));

    let next = tool(
        &child,
        &reply.id,
        "read",
        running(json!({ "path": "a.rs" }))?,
    )?;
    assert!(children.apply(&Change::PartUpdated(next)));
    let progress = children.progress(&child).ok_or("a watched child")?;
    assert_eq!(progress.steps, 2);
    assert_eq!(progress.current.as_deref(), Some("read a.rs"));
    Ok(())
}
