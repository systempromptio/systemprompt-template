//! Every word the language switch shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the language switch draws.
    pub(crate) enum LanguageWords {
        Language,
        Missing,
        Fallback,
        CreateFrom,
        Creating,
        NoRights,
        CmdOpen,
        CmdClose,
        CmdChoose,
        CmdCreate,
    }
}

impl Catalogue for LanguageWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

pub(super) fn say(word: LanguageWords, locale: Locale, args: &[(&'static str, &str)]) -> String {
    word.say(locale, args)
}

#[cfg(test)]
mod tests {
    use super::LanguageWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<LanguageWords>();
    }
}
