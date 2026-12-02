//! Every word the document editor's chrome shows, one table per language,
//! so the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the document editor's chrome draws.
    pub(crate) enum ChromeWords {
        Editor,
        Toolbar,
        Style,
        Paragraph,
        Heading1,
        Heading2,
        Heading3,
        Bulleted,
        Numbered,
        Quote,
        CodeBlock,
        Divider,
        PageBreak,
        Table,
        Undo,
        Redo,
        Bold,
        Italic,
        Underline,
        Strike,
        InlineCode,
        ClearFormat,
        Link,
        RemoveLink,
        LinkTitle,
        Indent,
        Outdent,
        More,
        Comment,
        Bubble,
        Slash,
        SlashEmpty,
        Mention,
        MentionEmpty,
        TableTools,
        AddRow,
        RemoveRow,
        AddColumn,
        RemoveColumn,
        HeaderRow,
        ShowSource,
        ShowRich,
        SourceNote,
        Words,
        Status,
        Saving,
        Saved,
        Unsaved,
        Offline,
        AccessChanged,
        Retry,
        ReadOnly,
        ReasonView,
        ReasonComment,
        ReasonRevoked,
        ReasonFormat,
        CmdMenuUp,
        CmdMenuDown,
        CmdMenuPick,
        CmdMenuClose,
        CmdStyles,
        CmdMore,
        CmdPerson,
        CmdSaveLink,
        CmdSource,
        CmdRetry,
    }
}

impl Catalogue for ChromeWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

pub(super) fn one(
    word: ChromeWords,
    locale: Locale,
    (name, value): (&'static str, &str),
) -> String {
    word.say(locale, &[(name, value)])
}

#[cfg(test)]
mod tests {
    use super::ChromeWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ChromeWords>();
    }
}
