//! The text a tool row shows: its label, its one-line subject and its outcome.

use serde_json::{Value, json};
use systemprompt_engine::store::ToolState;
use systemprompt_harness_views::transcript::tool_info::{
    Outcome, Phase, ToolKind, exit_code, summarize, truncate,
};

use crate::TestResult;

fn state(value: Value) -> TestResult<ToolState> {
    Ok(serde_json::from_value(value)?)
}

#[test]
fn an_unknown_tool_takes_the_generic_kind() -> TestResult {
    let call = state(json!({ "status": "running", "input": { "query": "x" }, "started": 1 }))?;
    let summary = summarize("vendor_lookup", &call);
    assert_eq!(summary.kind, ToolKind::External);
    assert_eq!(summary.subject, None);
    Ok(())
}

#[test]
fn a_shell_row_summarises_a_multi_line_command_on_one_line() -> TestResult {
    let call = state(
        json!({ "status": "running", "input": { "command": "cargo build\ncargo test" }, "started": 1 }),
    )?;
    assert_eq!(
        summarize("shell", &call).subject.as_deref(),
        Some("cargo build")
    );
    Ok(())
}

#[test]
fn a_failed_shell_call_reads_as_an_error_with_its_exit_code() -> TestResult {
    let call = state(json!({
        "status": "error",
        "input": { "command": "false" },
        "error": "exited with 1",
        "metadata": { "exit_code": 1 },
        "started": 1,
        "ended": 4
    }))?;
    let summary = summarize("shell", &call);
    assert_eq!(
        summary.phase,
        Phase::Failed(Outcome::Error("exited with 1".to_owned()))
    );
    assert_eq!(summary.duration_ms, Some(3));
    assert_eq!(exit_code(&call), Some(1));
    Ok(())
}

#[test]
fn text_within_its_limit_is_kept_and_longer_text_is_cut_with_an_ellipsis() {
    assert_eq!(truncate("short", 5), "short");
    assert_eq!(truncate("héllo wörld", 5), "héllo…");
}

#[test]
#[ignore = "parity ledger: truncation counts characters, not graphemes, so a combining mark can be cut from its letter"]
fn truncation_never_splits_a_grapheme() {
    let decomposed = "e\u{301}e\u{301}e\u{301}";
    assert_eq!(truncate(decomposed, 1), "e\u{301}…");
}
