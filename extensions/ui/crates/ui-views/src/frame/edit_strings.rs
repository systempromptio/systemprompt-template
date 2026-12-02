//! Every word of a session's edits: its changed files and their diffs, the
//! revert and its way back, and the rename; and the command table's names
//! for the session menu and the confirmations it opens.

use systemprompt_screens::diff::LineKind;

pub(crate) const CHANGES: &str = "Changes";
pub(crate) const CHANGED_FILES: &str = "Changed files";
pub(crate) const NO_CHANGES: &str = "No file changes";
pub(crate) const BACK: &str = "Back";
pub(crate) const DIFF: &str = "Diff";
pub(crate) const BINARY: &str = "A binary file; its changes are not shown";
pub(crate) const NO_LINES: &str = "No line changes";
pub(crate) const REVERT_TITLE: &str = "Revert to before this message";
pub(crate) const REVERT_BODY: &str = "This message and every message after it are hidden, and the file changes they made are undone. Restore brings both back until the next message is sent.";
pub(crate) const REVERT: &str = "Revert";
pub(crate) const REVERTED: &str =
    "Reverted to an earlier message. Sending a message makes it final.";
pub(crate) const RESTORE: &str = "Restore";
pub(crate) const MENU_RENAME: &str = "Rename";
pub(crate) const RENAME_TITLE: &str = "Rename session";
pub(crate) const RENAME_FIELD: &str = "Name";
pub(crate) const SAVE: &str = "Save";
pub(crate) const CMD_SIGN_OUT: &str = "Sign out";
pub(crate) const CMD_CLOSE_OTHER_TABS: &str = "Close the other tabs";
pub(crate) const CMD_SESSION_ACTION: &str = "Use the focused session menu choice";
pub(crate) const CMD_CONFIRM_DELETE: &str = "Delete the session";
pub(crate) const CMD_CANCEL_DELETE: &str = "Keep the session";
pub(crate) const CMD_OPEN_CHANGE: &str = "Open the focused changed file";
pub(crate) const CMD_CLOSE_CHANGE: &str = "Back to the changed files";
pub(crate) const CMD_EXPAND_FOLD: &str = "Show the focused unchanged lines";
pub(crate) const CMD_CONFIRM_REVERT: &str = "Revert to the message";
pub(crate) const CMD_CANCEL_REVERT: &str = "Keep the conversation";
pub(crate) const CMD_UNREVERT: &str = "Restore the reverted messages";
pub(crate) const CMD_CONFIRM_RENAME: &str = "Save the new name";
pub(crate) const CMD_CANCEL_RENAME: &str = "Keep the old name";

#[must_use]
pub(crate) fn stat(added: usize, removed: usize) -> String {
    format!("+{added} -{removed}")
}

#[must_use]
pub(crate) fn changed_file(path: &str, added: usize, removed: usize) -> String {
    format!("{path}, {added} added, {removed} removed")
}

#[must_use]
pub(crate) fn show_unchanged(hidden: usize) -> String {
    if hidden == 1 {
        "Show 1 unchanged line".to_owned()
    } else {
        format!("Show {hidden} unchanged lines")
    }
}

#[must_use]
pub(crate) fn cut(shown: usize) -> String {
    format!("Showing the first {shown} lines of this diff")
}

#[must_use]
pub(crate) fn line(kind: LineKind, number: Option<u32>, text: &str) -> String {
    let what = match kind {
        LineKind::Added => "Added",
        LineKind::Removed => "Removed",
        LineKind::Context => "Unchanged",
        LineKind::NoNewline => return "No newline at the end of the file".to_owned(),
    };
    number.map_or_else(
        || format!("{what}: {text}"),
        |n| format!("{what}, line {n}: {text}"),
    )
}
