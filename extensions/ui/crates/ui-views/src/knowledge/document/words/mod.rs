//! Every word the knowledge document page shows, one table per language, so the
//! view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the knowledge document page draws.
    pub(crate) enum DocumentWords {
        Page,
        Crumbs,
        Properties,
        ShowProperties,
        HideProperties,
        NoProperties,
        Property,
        Yes,
        No,
        NotSet,
        Revision,
        RevisionAnon,
        Files,
        File,
        Image,
        EmptyBody,
        Loading,
        Offline,
        Refused,
        Failed,
        Retry,
        NoDocument,
        Title,
        Editor,
        Body,
        Source,
        Save,
        Cancel,
        Clean,
        Dirty,
        Saving,
        Saved,
        SaveFailed,
        SaveOffline,
        ConflictTitle,
        Conflict,
        ConflictNext,
        Someone,
        KeepMine,
        TakeTheirs,
        DiscardTitle,
        DiscardText,
        Discard,
        KeepEditing,
        CmdCrumb,
        CmdProperties,
        CmdFlag,
        CmdOpenChoice,
        CmdCloseChoice,
        CmdChoose,
        CmdTag,
        CmdFile,
        CmdSave,
        CmdDiscard,
        CmdConfirmDiscard,
        CmdKeepEditing,
        CmdKeepMine,
        CmdTakeTheirs,
        CmdRetry,
    }
}

impl Catalogue for DocumentWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

pub(super) fn say(word: DocumentWords, locale: Locale, args: &[(&'static str, &str)]) -> String {
    word.say(locale, args)
}

#[cfg(test)]
mod tests {
    use super::DocumentWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<DocumentWords>();
    }
}
