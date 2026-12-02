//! Every word of a session's edits: its changed files and their diffs, the
//! revert and its way back, and the rename; and the command table's names
//! for the session menu and the confirmations it opens.

use systemprompt_screens::diff::LineKind;
use systemprompt_ui_components::locale::Plural;

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word a session's edits show.
    pub(crate) enum EditWords {
        Changes,
        ChangedFiles,
        NoChanges,
        Back,
        Diff,
        Binary,
        NoLines,
        RevertTitle,
        RevertBody,
        Revert,
        Reverted,
        Restore,
        MenuRename,
        RenameTitle,
        RenameField,
        Save,
        CmdSignOut,
        CmdCloseOtherTabs,
        CmdSessionAction,
        CmdConfirmDelete,
        CmdCancelDelete,
        CmdOpenChange,
        CmdCloseChange,
        CmdExpandFold,
        CmdConfirmRevert,
        CmdCancelRevert,
        CmdUnrevert,
        CmdConfirmRename,
        CmdCancelRename,
        ChangedFile,
        ShowUnchangedOne,
        ShowUnchangedOther,
        Cut,
        LineAdded,
        LineRemoved,
        LineContext,
        NoNewline,
        LineText,
        LineNumbered,
    }
}

impl Catalogue for EditWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[must_use]
pub(crate) fn stat(added: usize, removed: usize) -> String {
    format!("+{added} -{removed}")
}

#[must_use]
pub(crate) fn changed_file(locale: Locale, path: &str, added: usize, removed: usize) -> String {
    EditWords::ChangedFile.say(
        locale,
        &[
            ("path", path),
            ("added", &added.to_string()),
            ("removed", &removed.to_string()),
        ],
    )
}

#[must_use]
pub(crate) fn show_unchanged(locale: Locale, hidden: usize) -> String {
    Plural::new(EditWords::ShowUnchangedOne, EditWords::ShowUnchangedOther).say(
        locale,
        hidden as u64,
        &[],
    )
}

#[must_use]
pub(crate) fn cut(locale: Locale, shown: usize) -> String {
    EditWords::Cut.say(locale, &[("shown", &shown.to_string())])
}

#[must_use]
pub(crate) fn line(locale: Locale, kind: LineKind, number: Option<u32>, text: &str) -> String {
    let what = match kind {
        LineKind::Added => EditWords::LineAdded,
        LineKind::Removed => EditWords::LineRemoved,
        LineKind::Context => EditWords::LineContext,
        LineKind::NoNewline => return EditWords::NoNewline.text(locale).to_owned(),
    }
    .text(locale);
    number.map_or_else(
        || EditWords::LineText.say(locale, &[("what", what), ("text", text)]),
        |n| {
            EditWords::LineNumbered.say(
                locale,
                &[("what", what), ("line", &n.to_string()), ("text", text)],
            )
        },
    )
}

#[must_use]
pub(crate) const fn english(key: EditWords) -> &'static str {
    en::text(key)
}

#[cfg(test)]
mod tests {
    use super::EditWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<EditWords>();
    }
}
