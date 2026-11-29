//! What a tool row reads from its call: the kind of tool, its salient
//! argument, where the call stands and how it ended.

use serde_json::{Value, json};
use systemprompt_engine::run::denied;
use systemprompt_engine::store::{SessionId, ToolState};
use systemprompt_harness::client::screen::diff::{LineKind, Patch};
use systemprompt_harness_views::transcript::tool_info::{
    Outcome, Phase, ToolKind, exit_code, summarize, todos,
};

use super::fixtures::{done, failed, running, state};
use crate::TestResult;

const EDIT_DIFF: &str = "--- a/src/a.rs
+++ b/src/a.rs
@@ -1,3 +1,3 @@
 fn main() {
-    old();
+    new();
 }
";

#[test]
fn tool_rows_carry_their_phase_and_salient_argument_through_each_stage() -> TestResult {
    let pending = |input: Value| state(json!({ "status": "pending", "input": input }));
    let rejected = json!({ denied::KEY: denied::REJECTED });
    let cases = [
        (
            "read",
            running(json!({ "path": "src/a.rs", "offset": 10, "limit": 80 }))?,
            ToolKind::Read,
            Phase::Running,
            Some("src/a.rs"),
        ),
        (
            "read",
            done(json!({ "path": "src/b.rs" }), "fn b() {}", json!({}))?,
            ToolKind::Read,
            Phase::Done,
            Some("src/b.rs"),
        ),
        (
            "glob",
            pending(json!("{\"pat"))?,
            ToolKind::Glob,
            Phase::Pending,
            None,
        ),
        (
            "glob",
            done(
                json!({ "pattern": "**/*.rs", "path": "src" }),
                "a.rs",
                json!({}),
            )?,
            ToolKind::Glob,
            Phase::Done,
            Some("**/*.rs"),
        ),
        (
            "grep",
            done(json!({ "pattern": "TODO" }), "a.rs:1", json!({}))?,
            ToolKind::Grep,
            Phase::Done,
            Some("TODO"),
        ),
        (
            "grep",
            failed(json!({ "pattern": "secret" }), "refused", rejected)?,
            ToolKind::Grep,
            Phase::Failed(Outcome::Rejected(None)),
            Some("secret"),
        ),
        (
            "write",
            running(json!({ "path": "new.rs" }))?,
            ToolKind::Write,
            Phase::Running,
            Some("new.rs"),
        ),
        (
            "shell",
            pending(json!(""))?,
            ToolKind::Shell,
            Phase::Pending,
            None,
        ),
    ];
    for (name, call, kind, phase, subject) in cases {
        let summary = summarize(name, &call);
        assert_eq!(summary.kind, kind, "{name}");
        assert_eq!(summary.phase, phase, "{name}");
        assert_eq!(summary.subject.as_deref(), subject, "{name}");
    }
    Ok(())
}

#[test]
fn a_failed_call_keeps_its_whole_error_text() -> TestResult {
    let error = "No such directory\n  while listing docs";
    let call = failed(json!({ "pattern": "*.md" }), error, json!({}))?;
    let summary = summarize("glob", &call);
    assert_eq!(summary.subject.as_deref(), Some("*.md"));
    assert_eq!(
        summary.phase,
        Phase::Failed(Outcome::Error(error.to_owned()))
    );
    assert_eq!(summary.duration_ms, Some(8));
    Ok(())
}

#[test]
fn a_shell_call_names_its_command_while_running_and_once_finished() -> TestResult {
    let live = running(json!({ "command": "npm test", "workdir": "web" }))?;
    let summary = summarize("shell", &live);
    assert_eq!(summary.kind, ToolKind::Shell);
    assert_eq!(summary.phase, Phase::Running);
    assert_eq!(summary.subject.as_deref(), Some("npm test"));
    assert_eq!(summary.duration_ms, None);

    let lines: Vec<String> = (1..=20).map(|line| format!("line {line}")).collect();
    let ended = done(
        json!({ "command": "seq 20" }),
        &lines.join("\n"),
        json!({ "exit_code": 0 }),
    )?;
    let summary = summarize("shell", &ended);
    assert_eq!(summary.phase, Phase::Done);
    assert_eq!(summary.subject.as_deref(), Some("seq 20"));
    assert_eq!(summary.duration_ms, Some(8));
    assert_eq!(exit_code(&ended), Some(0));

    let broken = failed(json!({ "command": "false" }), "Command failed", json!({}))?;
    assert_eq!(
        summarize("shell", &broken).phase,
        Phase::Failed(Outcome::Error("Command failed".to_owned()))
    );
    Ok(())
}

#[test]
fn an_edit_row_names_its_file_and_its_diff_pairs_the_old_line_with_the_new() -> TestResult {
    let edit = done(
        json!({ "path": "src/a.rs" }),
        "Edited",
        json!({ "diff": EDIT_DIFF }),
    )?;
    let write = done(
        json!({ "path": "src/new.rs", "content": "fn main() {}" }),
        "Wrote",
        json!({}),
    )?;
    let preparing = state(json!({ "status": "pending", "input": "{\"pa" }))?;
    assert_eq!(summarize("edit", &edit).kind, ToolKind::Edit);
    assert_eq!(
        summarize("edit", &edit).subject.as_deref(),
        Some("src/a.rs")
    );
    assert_eq!(summarize("write", &write).kind, ToolKind::Write);
    assert_eq!(
        summarize("write", &write).subject.as_deref(),
        Some("src/new.rs")
    );
    assert_eq!(summarize("edit", &preparing).phase, Phase::Pending);
    assert_eq!(summarize("edit", &preparing).subject, None);

    let ToolState::Completed { metadata, .. } = &edit else {
        return Err("a completed edit".into());
    };
    let diff = metadata
        .get("diff")
        .and_then(Value::as_str)
        .ok_or("the diff an edit records")?;
    let patch = Patch::parse(diff);
    let file = patch.files.first().ok_or("one changed file")?;
    assert_eq!(file.display_path(), "src/a.rs");
    assert_eq!((file.stat().added, file.stat().removed), (1, 1));
    let changed: Vec<_> = file
        .hunks
        .iter()
        .flat_map(|hunk| hunk.lines.iter())
        .filter(|line| line.kind != LineKind::Context)
        .map(|line| (line.kind, line.old_line, line.new_line, line.text.as_str()))
        .collect();
    assert_eq!(
        changed,
        [
            (LineKind::Removed, Some(2), None, "    old();"),
            (LineKind::Added, None, Some(2), "    new();"),
        ]
    );
    Ok(())
}

#[test]
#[ignore = "parity ledger: a tool the shell does not know gets no subject, so its row shows the name alone and its inputs only once expanded"]
fn a_generic_tool_row_summarises_its_plain_inputs() -> TestResult {
    let input = json!({ "url": "https://example.com", "depth": 2, "options": { "deep": true } });
    let call = done(input, "fetched 3 pages", json!({}))?;
    let subject = summarize("vendor_fetch", &call).subject.unwrap_or_default();
    assert!(subject.contains("https://example.com"), "{subject}");
    assert!(subject.contains('2'), "{subject}");
    assert!(!subject.contains("deep"), "{subject}");
    Ok(())
}

#[test]
fn a_failed_todo_update_reads_as_a_failure_and_a_question_in_flight_as_running() -> TestResult {
    let broken = failed(json!({}), "bad todos", json!({}))?;
    let summary = summarize("todo", &broken);
    assert_eq!(summary.kind, ToolKind::Todo);
    assert_eq!(
        summary.phase,
        Phase::Failed(Outcome::Error("bad todos".to_owned()))
    );
    assert!(todos(&broken).is_empty());

    let asking = running(json!({ "questions": [{ "question": "A?" }, { "question": "B?" }] }))?;
    let summary = summarize("question", &asking);
    assert_eq!(summary.kind, ToolKind::Question);
    assert_eq!(summary.phase, Phase::Running);
    Ok(())
}

#[test]
fn a_finished_task_is_labelled_by_its_description_and_a_patch_by_its_files() -> TestResult {
    let task = done(
        json!({ "agent": "explore", "description": "Find it" }),
        "Found.",
        json!({}),
    )?;
    let summary = summarize("task", &task);
    assert_eq!(summary.kind, ToolKind::Task);
    assert_eq!(summary.phase, Phase::Done);
    assert_eq!(summary.subject.as_deref(), Some("Find it"));

    let patch = done(json!({}), "", json!({ "files": ["a", "b"] }))?;
    let summary = summarize("patch", &patch);
    assert_eq!(summary.kind, ToolKind::Patch);
    assert_eq!(summary.subject.as_deref(), Some("a, b"));
    Ok(())
}

#[test]
fn a_task_row_keeps_its_description_from_running_to_finished() -> TestResult {
    let child = SessionId::mint(&crate::IDS);
    let input = json!({ "description": "Survey the views", "agent": "explore" });
    let live = state(json!({
        "status": "running",
        "input": input,
        "metadata": { "session_id": child.to_string() },
        "started": 1
    }))?;
    let ended = done(input, "done", json!({ "session_id": child.to_string() }))?;
    let stages = [(live, Phase::Running, None), (ended, Phase::Done, Some(8))];
    for (call, phase, duration) in stages {
        let summary = summarize("task", &call);
        assert_eq!(summary.kind, ToolKind::Task);
        assert_eq!(summary.subject.as_deref(), Some("Survey the views"));
        assert_eq!(summary.phase, phase);
        assert_eq!(summary.duration_ms, duration);
    }
    Ok(())
}
