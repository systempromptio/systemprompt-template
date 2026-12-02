//! The hello window's words, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word the hello window shows.
    pub(crate) enum HelloWords {
        Greeting,
        GreetingLabel,
    }
}

impl Catalogue for HelloWords {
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
pub(crate) const fn english(key: HelloWords) -> &'static str {
    en::text(key)
}

#[cfg(test)]
mod tests {
    use super::HelloWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<HelloWords>();
    }
}
