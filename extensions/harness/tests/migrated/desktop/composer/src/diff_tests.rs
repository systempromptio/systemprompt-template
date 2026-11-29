//! Diffs as a tool row and the change viewer read them.

use systemprompt_harness::client::screen::diff::{FileStatus, LineKind, Patch};

const ADDED: &str = "diff --git a/notes.txt b/notes.txt
new file mode 100644
--- /dev/null
+++ b/notes.txt
@@ -0,0 +1,3 @@
+one
+two
+three
\\ No newline at end of file
";

#[test]
fn a_patch_adding_a_whole_file_numbers_its_new_lines_and_keeps_the_marker() {
    let patch = Patch::parse(ADDED);
    assert_eq!(patch.files.len(), 1);
    let file = &patch.files[0];
    assert_eq!(file.status, FileStatus::Added);
    assert_eq!(file.display_path(), "notes.txt");
    let lines = &file.hunks[0].lines;
    let numbers: Vec<Option<u32>> = lines.iter().map(|line| line.new_line).collect();
    assert_eq!(numbers, [Some(1), Some(2), Some(3), None]);
    assert_eq!(lines[3].kind, LineKind::NoNewline);
}

#[test]
fn a_patch_reports_each_files_path_and_line_counts() {
    let text = "diff --git a/a.rs b/a.rs
--- a/a.rs
+++ b/a.rs
@@ -1,2 +1,2 @@
-old
+new
 same
diff --git a/b.rs b/b.rs
--- a/b.rs
+++ b/b.rs
@@ -1,1 +1,3 @@
 keep
+one
+two
";
    let patch = Patch::parse(text);
    let files: Vec<(&str, usize, usize)> = patch
        .files
        .iter()
        .map(|file| (file.display_path(), file.stat().added, file.stat().removed))
        .collect();
    assert_eq!(files, [("a.rs", 1, 1), ("b.rs", 2, 0)]);
    assert_eq!(patch.stat().added, 3);
    assert_eq!(patch.stat().removed, 1);
}

#[test]
fn every_kind_of_file_change_is_told_apart() {
    let text = "diff --git a/new.rs b/new.rs
new file mode 100644
--- /dev/null
+++ b/new.rs
@@ -0,0 +1,1 @@
+fn main() {}
diff --git a/gone.rs b/gone.rs
deleted file mode 100644
--- a/gone.rs
+++ /dev/null
@@ -1,1 +0,0 @@
-fn gone() {}
diff --git a/old name.rs b/new name.rs
similarity index 100%
rename from old name.rs
rename to new name.rs
diff --git a/kept.rs b/kept.rs
--- a/kept.rs
+++ b/kept.rs
@@ -1,1 +1,1 @@
-a
+b
";
    let patch = Patch::parse(text);
    let statuses: Vec<(&str, FileStatus)> = patch
        .files
        .iter()
        .map(|file| (file.display_path(), file.status))
        .collect();
    assert_eq!(
        statuses,
        [
            ("new.rs", FileStatus::Added),
            ("gone.rs", FileStatus::Deleted),
            ("new name.rs", FileStatus::Renamed),
            ("kept.rs", FileStatus::Modified),
        ]
    );
}

#[test]
fn a_hash_in_a_file_name_is_part_of_the_path() {
    let text = "--- a/notes/#draft#.md\n+++ b/notes/#draft#.md\n@@ -1,1 +1,1 @@\n-a\n+b\n";
    let patch = Patch::parse(text);
    assert_eq!(patch.files[0].display_path(), "notes/#draft#.md");
}
