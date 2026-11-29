//! Patches as a tool row reads them: a large new file, a deleted file and a
//! binary change.

use std::fmt::Write as _;

use systemprompt_harness::client::screen::diff::{FileStatus, LineKind, Patch};

use crate::TestResult;

const ROWS: u32 = 7_500;

#[test]
fn a_large_added_file_parses_to_one_hunk_numbered_to_its_last_line() -> TestResult {
    let mut text = format!("--- /dev/null\n+++ b/rows.json\n@@ -0,0 +1,{ROWS} @@\n");
    for row in 0..ROWS {
        writeln!(text, "+  \"row-{row:04}\": \"value\",")?;
    }
    let patch = Patch::parse(&text);
    assert_eq!(patch.files.len(), 1);
    let file = patch.files.first().ok_or("one added file")?;
    assert_eq!(file.status, FileStatus::Added);
    assert_eq!(file.display_path(), "rows.json");
    assert_eq!(file.hunks.len(), 1);
    let lines = &file.hunks.first().ok_or("one hunk")?.lines;
    assert_eq!(lines.len(), usize::try_from(ROWS)?);
    assert!(lines.iter().all(|line| line.kind == LineKind::Added));
    let last = lines.last().ok_or("a last line")?;
    assert_eq!(last.new_line, Some(ROWS));
    assert_eq!(last.text, "  \"row-7499\": \"value\",");
    assert_eq!(patch.stat().added, usize::try_from(ROWS)?);
    assert_eq!(patch.stat().removed, 0);
    Ok(())
}

#[test]
fn a_deleted_file_counts_its_removed_lines_and_a_binary_change_counts_none() -> TestResult {
    let text = "--- a/gone.rs
+++ /dev/null
@@ -1 +0,0 @@
-fn gone() {}
diff --git a/bin.dat b/bin.dat
Binary files a/bin.dat and b/bin.dat differ
";
    let patch = Patch::parse(text);
    assert_eq!(patch.files.len(), 2);
    let gone = patch.files.first().ok_or("the deleted file")?;
    assert_eq!(gone.status, FileStatus::Deleted);
    assert_eq!(gone.display_path(), "gone.rs");
    assert_eq!((gone.stat().added, gone.stat().removed), (0, 1));
    let binary = patch.files.get(1).ok_or("the binary file")?;
    assert!(binary.binary);
    assert_eq!(binary.display_path(), "bin.dat");
    assert!(binary.stat().is_empty());
    Ok(())
}
