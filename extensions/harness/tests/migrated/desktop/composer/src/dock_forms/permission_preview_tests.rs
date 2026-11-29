//! What a permission request shows of the action it asks for: the command,
//! address or path its metadata names, and the diff it carries, read into
//! hunks and numbered lines.

use serde_json::{Value, json};
use systemprompt_harness::client::screen::diff::{LineKind, Patch};
use systemprompt_harness_views::docks::permission_info::{Preview, preview};

use crate::TestResult;

const EDIT: &str = "--- notes.txt
+++ notes.txt
@@ -2,3 +2,3 @@
 alpha
-beta
+gamma
 delta
";

#[test]
fn a_request_previews_the_command_address_or_path_its_own_metadata_names() {
    assert_eq!(
        preview(&json!({ "command": "git status --short" })),
        Some(Preview::Command("git status --short".to_owned()))
    );
    assert_eq!(
        preview(&json!({ "url": "https://example.test/page" })),
        Some(Preview::Url("https://example.test/page".to_owned()))
    );
    assert_eq!(
        preview(&json!({ "path": "/work/src/main.rs" })),
        Some(Preview::Path("/work/src/main.rs".to_owned()))
    );
    assert_eq!(
        preview(&json!({ "files": ["a.rs", "b.rs"] })),
        Some(Preview::Path("a.rs, b.rs".to_owned()))
    );
    assert_eq!(preview(&json!({ "command": "   " })), None);
    assert_eq!(preview(&json!({})), None);
    assert_eq!(preview(&Value::Null), None);
}

#[test]
fn a_diff_in_the_metadata_is_previewed_ahead_of_the_command_address_and_path() {
    let metadata = json!({
        "path": "notes.txt",
        "url": "https://example.test/page",
        "command": "apply",
        "diff": EDIT,
    });
    assert_eq!(
        preview(&metadata),
        Some(Preview::Diff(EDIT.trim().to_owned()))
    );
    assert_eq!(
        preview(&json!({ "path": "notes.txt", "diff": "" })),
        Some(Preview::Path("notes.txt".to_owned()))
    );
}

#[test]
fn the_diff_a_request_carries_is_read_into_its_hunk_ranges_and_numbered_lines() -> TestResult {
    let patch = Patch::parse(EDIT);
    assert_eq!(patch.files.len(), 1);
    let file = patch.files.first().ok_or("the patch names one file")?;
    assert_eq!(file.display_path(), "notes.txt");
    let hunk = file.hunks.first().ok_or("the file has one hunk")?;
    assert_eq!(
        (hunk.old_start, hunk.old_len, hunk.new_start, hunk.new_len),
        (2, 3, 2, 3)
    );
    let kinds: Vec<LineKind> = hunk.lines.iter().map(|line| line.kind).collect();
    assert_eq!(
        kinds,
        [
            LineKind::Context,
            LineKind::Removed,
            LineKind::Added,
            LineKind::Context
        ]
    );
    let old: Vec<Option<u32>> = hunk.lines.iter().map(|line| line.old_line).collect();
    let new: Vec<Option<u32>> = hunk.lines.iter().map(|line| line.new_line).collect();
    assert_eq!(old, [Some(2), Some(3), None, Some(4)]);
    assert_eq!(new, [Some(2), None, Some(3), Some(4)]);
    assert_eq!((file.stat().added, file.stat().removed), (1, 1));
    Ok(())
}

#[test]
fn a_hunk_header_without_a_count_covers_one_line_and_the_missing_newline_marker_is_kept()
-> TestResult {
    let text = "--- empty.txt\n+++ empty.txt\n@@ -0,0 +1 @@\n+only\n\\ No newline at end of file\n";
    let patch = Patch::parse(text);
    let file = patch.files.first().ok_or("the patch names one file")?;
    let hunk = file.hunks.first().ok_or("the file has one hunk")?;
    assert_eq!(
        (hunk.old_start, hunk.old_len, hunk.new_start, hunk.new_len),
        (0, 0, 1, 1)
    );
    let kinds: Vec<LineKind> = hunk.lines.iter().map(|line| line.kind).collect();
    assert_eq!(kinds, [LineKind::Added, LineKind::NoNewline]);
    let added = hunk.lines.first().ok_or("the hunk adds one line")?;
    assert_eq!((added.new_line, added.text.as_str()), (Some(1), "only"));
    Ok(())
}

#[test]
#[ignore = "parity ledger: a hunk with fewer lines than its header counts is shown as far as it goes instead of being refused"]
fn a_hunk_shorter_than_its_header_is_refused() {
    assert!(Patch::parse("@@ -1,2 +1,2 @@\n-a\n").is_empty());
}
