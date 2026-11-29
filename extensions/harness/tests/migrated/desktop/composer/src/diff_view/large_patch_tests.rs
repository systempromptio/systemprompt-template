//! Whole-file additions and deletions, however long, and patches that are
//! partial or mixed.

use systemprompt_harness::client::screen::diff::{
    FileStatus, LineKind, Patch, Segment, fold_unchanged,
};

use crate::TestResult;

fn added_file(name: &str, lines: usize) -> String {
    let body = (0..lines)
        .map(|index| format!("+row-{index:05}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!("--- /dev/null\n+++ b/{name}\n@@ -0,0 +1,{lines} @@\n{body}\n")
}

#[test]
fn an_added_file_of_any_length_is_one_hunk_shown_whole_from_its_first_line_to_its_last()
-> TestResult {
    for count in [3000_usize, 7500, 10_500] {
        let patch = Patch::parse(&added_file("snapshot.json", count));
        assert_eq!(patch.files.len(), 1);
        let file = patch.files.first().ok_or("no file was parsed")?;
        assert_eq!(file.status, FileStatus::Added);
        assert_eq!(file.display_path(), "snapshot.json");
        assert_eq!(file.stat().added, count);
        assert_eq!(file.hunks.len(), 1);
        let hunk = file.hunks.first().ok_or("no hunk was parsed")?;
        let length = u32::try_from(count)?;
        assert_eq!((hunk.new_start, hunk.new_len), (1, length));
        assert_eq!(hunk.lines.len(), count);
        let first = hunk.lines.first().ok_or("the hunk has no first line")?;
        let last = hunk.lines.last().ok_or("the hunk has no last line")?;
        let end = format!("row-{:05}", count - 1);
        assert_eq!(
            (first.new_line, first.text.as_str()),
            (Some(1), "row-00000")
        );
        assert_eq!(
            (last.new_line, last.text.as_str()),
            (Some(length), end.as_str())
        );
        assert_eq!(
            fold_unchanged(&hunk.lines, 3, 4),
            [Segment::Lines(0..count)]
        );
    }
    Ok(())
}

#[test]
fn a_partial_or_mixed_patch_stays_one_hunk_with_the_lines_it_has() -> TestResult {
    let cases = [
        (
            "@@ -4 +4 @@\n-was\n+is",
            vec![LineKind::Removed, LineKind::Added],
        ),
        (
            "@@ -0,0 +1,5 @@\n+alpha\n+beta",
            vec![LineKind::Added, LineKind::Added],
        ),
        (
            "@@ -0,0 +1,2 @@\n+alpha\n beta",
            vec![LineKind::Added, LineKind::Context],
        ),
    ];
    for (text, expected) in cases {
        let patch = Patch::parse(text);
        assert_eq!(patch.files.len(), 1, "{text:?}");
        let file = patch.files.first().ok_or("no file was parsed")?;
        assert_eq!(file.hunks.len(), 1, "{text:?}");
        let hunk = file.hunks.first().ok_or("no hunk was parsed")?;
        let kinds: Vec<LineKind> = hunk.lines.iter().map(|line| line.kind).collect();
        assert_eq!(kinds, expected, "{text:?}");
    }
    Ok(())
}

#[test]
fn a_file_only_added_or_only_deleted_has_lines_on_one_side_only() -> TestResult {
    let added = Patch::parse("--- /dev/null\n+++ b/src/fresh.txt\n@@ -0,0 +1 @@\n+whole line\n");
    let file = added.files.first().ok_or("the added file was not parsed")?;
    assert_eq!(file.status, FileStatus::Added);
    assert_eq!(file.display_path(), "src/fresh.txt");
    let sides: Vec<(Option<u32>, Option<u32>)> = file
        .hunks
        .iter()
        .flat_map(|hunk| hunk.lines.iter())
        .map(|line| (line.old_line, line.new_line))
        .collect();
    assert_eq!(sides, [(None, Some(1))]);

    let deleted = Patch::parse("--- a/src/stale.txt\n+++ /dev/null\n@@ -1 +0,0 @@\n-whole line\n");
    let file = deleted
        .files
        .first()
        .ok_or("the deleted file was not parsed")?;
    assert_eq!(file.status, FileStatus::Deleted);
    assert_eq!(file.display_path(), "src/stale.txt");
    let sides: Vec<(Option<u32>, Option<u32>)> = file
        .hunks
        .iter()
        .flat_map(|hunk| hunk.lines.iter())
        .map(|line| (line.old_line, line.new_line))
        .collect();
    assert_eq!(sides, [(Some(1), None)]);
    Ok(())
}
