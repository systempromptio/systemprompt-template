//! Every word of a session's edits: its changed files and their diffs, the
//! revert and its way back, and the rename.

use systemprompt_screens::diff::LineKind;

pub const CHANGES: &str = "Changes";
pub const CHANGED_FILES: &str = "Changed files";
pub const NO_CHANGES: &str = "No file changes";
pub const BACK: &str = "Back";
pub const DIFF: &str = "Diff";
pub const BINARY: &str = "A binary file; its changes are not shown";
pub const NO_LINES: &str = "No line changes";
pub const REVERT_TITLE: &str = "Revert to before this message?";
pub const REVERT_BODY: &str = "This message and every message after it are hidden, and the file changes they made are undone. Restore brings both back until the next message is sent.";
pub const REVERT: &str = "Revert";
pub const REVERTED: &str = "Reverted to an earlier message. Sending a message makes it final.";
pub const RESTORE: &str = "Restore";
pub const MENU_RENAME: &str = "Rename";
pub const RENAME_TITLE: &str = "Rename session";
pub const RENAME_FIELD: &str = "Name";
pub const SAVE: &str = "Save";

#[must_use]
pub fn stat(added: usize, removed: usize) -> String {
    format!("+{added} -{removed}")
}

#[must_use]
pub fn changed_file(path: &str, added: usize, removed: usize) -> String {
    format!("{path}, {added} added, {removed} removed")
}

#[must_use]
pub fn show_unchanged(hidden: usize) -> String {
    if hidden == 1 {
        "Show 1 unchanged line".to_owned()
    } else {
        format!("Show {hidden} unchanged lines")
    }
}

#[must_use]
pub fn cut(shown: usize) -> String {
    format!("Showing the first {shown} lines of this diff")
}

#[must_use]
pub fn line(kind: LineKind, number: Option<u32>, text: &str) -> String {
    let what = match kind {
        LineKind::Added => "Added",
        LineKind::Removed => "Removed",
        LineKind::Context => "Unchanged",
        LineKind::NoNewline => return "No newline at the end of the file".to_owned(),
    };
    match number {
        Some(n) => format!("{what}, line {n}: {text}"),
        None => format!("{what}: {text}"),
    }
}
