//! What the row of a patch call reads from the call: the files it touched.

use serde_json::json;
use systemprompt_engine::store::ToolState;
use systemprompt_harness_views::transcript::tool_info::{Phase, ToolKind, summarize};

use crate::TestResult;

#[test]
fn a_patch_row_names_the_files_it_touched_in_the_order_reported() -> TestResult {
    let call: ToolState = serde_json::from_value(json!({
        "status": "completed",
        "input": {},
        "output": "2 files changed",
        "title": "patch",
        "metadata": { "files": ["src/fresh.rs", "src/stale.rs"], "diff": "" },
        "started": 1,
        "ended": 3
    }))?;
    let summary = summarize("patch", &call);
    assert_eq!(summary.kind, ToolKind::Patch);
    assert_eq!(summary.phase, Phase::Done);
    assert_eq!(
        summary.subject.as_deref(),
        Some("src/fresh.rs, src/stale.rs")
    );
    Ok(())
}

#[test]
fn a_patch_row_that_reports_no_files_has_no_subject() -> TestResult {
    let call: ToolState = serde_json::from_value(json!({
        "status": "running",
        "input": {},
        "started": 1
    }))?;
    assert_eq!(summarize("patch", &call).subject, None);
    Ok(())
}
