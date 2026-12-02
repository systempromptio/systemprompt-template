//! A session's edits' words in English.

use super::EditWords;

#[must_use]
pub(super) const fn text(key: EditWords) -> &'static str {
    match key {
        EditWords::Changes => "Changes",
        EditWords::ChangedFiles => "Changed files",
        EditWords::NoChanges => "No file changes",
        EditWords::Back => "Back",
        EditWords::Diff => "Diff",
        EditWords::Binary => "A binary file; its changes are not shown",
        EditWords::NoLines => "No line changes",
        EditWords::RevertTitle => "Revert to before this message",
        EditWords::RevertBody => {
            "This message and every message after it are hidden, and the file changes they made are undone. Restore brings both back until the next message is sent."
        },
        EditWords::Revert => "Revert",
        EditWords::Reverted => "Reverted to an earlier message. Sending a message makes it final.",
        EditWords::Restore => "Restore",
        EditWords::MenuRename => "Rename",
        EditWords::RenameTitle => "Rename session",
        EditWords::RenameField => "Name",
        EditWords::Save => "Save",
        EditWords::CmdSignOut => "Sign out",
        EditWords::CmdCloseOtherTabs => "Close the other tabs",
        EditWords::CmdSessionAction => "Use the focused session menu choice",
        EditWords::CmdConfirmDelete => "Delete the session",
        EditWords::CmdCancelDelete => "Keep the session",
        EditWords::CmdOpenChange => "Open the focused changed file",
        EditWords::CmdCloseChange => "Back to the changed files",
        EditWords::CmdExpandFold => "Show the focused unchanged lines",
        EditWords::CmdConfirmRevert => "Revert to the message",
        EditWords::CmdCancelRevert => "Keep the conversation",
        EditWords::CmdUnrevert => "Restore the reverted messages",
        EditWords::CmdConfirmRename => "Save the new name",
        EditWords::CmdCancelRename => "Keep the old name",
        EditWords::ChangedFile => "{{path}}, {{added}} added, {{removed}} removed",
        EditWords::ShowUnchangedOne => "Show {{count}} unchanged line",
        EditWords::ShowUnchangedOther => "Show {{count}} unchanged lines",
        EditWords::Cut => "Showing the first {{shown}} lines of this diff",
        EditWords::LineAdded => "Added",
        EditWords::LineRemoved => "Removed",
        EditWords::LineContext => "Unchanged",
        EditWords::NoNewline => "No newline at the end of the file",
        EditWords::LineText => "{{what}}: {{text}}",
        EditWords::LineNumbered => "{{what}}, line {{line}}: {{text}}",
    }
}
