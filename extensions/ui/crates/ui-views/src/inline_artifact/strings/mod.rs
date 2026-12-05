//! The words an inline artifact shows that the artifact section's own
//! catalogue does not hold, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum InlineWords {
        Region,
        FilterHint,
        SortedBy,
        Yes,
        No,
        Done,
        NotDone,
        CellHint,
        NewItem,
        Actions,
        ItemField,
        MarkdownField,
    }
}

impl Catalogue for InlineWords {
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
pub(crate) fn sorted_by(locale: Locale, column: &str, order: &str) -> String {
    InlineWords::SortedBy.say(locale, &[("column", column), ("order", order)])
}

#[cfg(test)]
mod tests {
    use super::InlineWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<InlineWords>();
    }
}
