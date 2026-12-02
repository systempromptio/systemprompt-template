//! Every word the deck view shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    // Why: a word or sentence the deck view draws.
    pub(crate) enum SlidesWords {
        Deck,
        Bar,
        Filmstrip,
        Slide,
        Position,
        AddSlide,
        Duplicate,
        Delete,
        AddText,
        AddImage,
        Present,
        ExitPresent,
        NewSlideTitle,
        NewSlideBody,
        NewText,
        Stage,
        MoveGrip,
        ResizeGrip,
        GripKeys,
        RemoveShape,
        ShapeText,
        Image,
        Table,
        Embedded,
        Rectangle,
        Ellipse,
        Line,
        Locked,
        Hint,
        Notes,
        NoNotes,
        Layout,
        LayoutTitleAndContent,
        LayoutTitle,
        LayoutBlank,
        ReadOnly,
        Empty,
        Peer,
        CmdPick,
        CmdPrevious,
        CmdNext,
        CmdFirst,
        CmdLast,
        CmdAdd,
        CmdDuplicate,
        CmdDelete,
        CmdEarlier,
        CmdLater,
        CmdText,
        CmdImage,
        CmdSelect,
        CmdNextShape,
        CmdClear,
        CmdEdit,
        CmdDeleteShape,
        CmdPresent,
        CmdExit,
    }
}

impl Catalogue for SlidesWords {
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
    word: SlidesWords,
    locale: Locale,
    (name, value): (&'static str, &str),
) -> String {
    word.say(locale, &[(name, value)])
}

pub(super) fn of(word: SlidesWords, locale: Locale, number: usize, count: usize) -> String {
    word.say(
        locale,
        &[
            ("number", &number.to_string()),
            ("count", &count.to_string()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::SlidesWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<SlidesWords>();
    }
}
