//! What a tool row shows for a failed, stopped, searching or patching call,
//! and which tool names it knows.

use serde_json::json;
use systemprompt_engine::run::denied;
use systemprompt_harness_views::transcript::tool_info::{Outcome, Phase, ToolKind, summarize};

use crate::TestResult;
use crate::transcript_client::fixtures::{done, failed, state};

#[test]
fn a_failed_call_keeps_its_salient_argument_and_reads_as_failed() -> TestResult {
    let call = failed(json!({ "path": "src/index.rs" }), "No such file", json!({}))?;
    let summary = summarize("read", &call);
    assert_eq!(summary.subject.as_deref(), Some("src/index.rs"));
    assert_eq!(
        summary.phase,
        Phase::Failed(Outcome::Error("No such file".to_owned()))
    );
    Ok(())
}

#[test]
fn a_call_the_person_stopped_reads_as_aborted() -> TestResult {
    let call = failed(
        json!({ "command": "sleep 60" }),
        "stopped",
        json!({ denied::KEY: denied::ABORTED }),
    )?;
    let summary = summarize("shell", &call);
    assert_eq!(summary.phase, Phase::Failed(Outcome::Aborted));
    assert_eq!(summary.subject.as_deref(), Some("sleep 60"));
    Ok(())
}

#[test]
fn a_search_row_is_labelled_by_its_pattern() -> TestResult {
    let call = done(
        json!({ "pattern": "*.rs" }),
        "src/a.rs\nsrc/b.rs",
        json!({}),
    )?;
    let summary = summarize("glob", &call);
    assert_eq!(summary.kind, ToolKind::Glob);
    assert_eq!(summary.subject.as_deref(), Some("*.rs"));
    Ok(())
}

#[test]
fn a_patch_row_lists_only_the_file_names_it_can_read_and_none_while_pending() -> TestResult {
    let pending = state(json!({ "status": "pending", "input": {} }))?;
    assert_eq!(summarize("patch", &pending).subject, None);
    let call = done(
        json!({}),
        "",
        json!({ "files": ["a.rs", null, 3, { "file": "c.rs" }, "b.rs"] }),
    )?;
    assert_eq!(
        summarize("patch", &call).subject.as_deref(),
        Some("a.rs, b.rs")
    );
    Ok(())
}

#[test]
#[ignore = "parity ledger: tool names are read as written, so the bash and apply_patch aliases take the generic kind"]
fn persisted_tool_aliases_read_as_their_current_kinds() -> TestResult {
    let call = done(json!({}), "", json!({}))?;
    assert_eq!(summarize("bash", &call).kind, ToolKind::Shell);
    assert_eq!(summarize("apply_patch", &call).kind, ToolKind::Patch);
    Ok(())
}
