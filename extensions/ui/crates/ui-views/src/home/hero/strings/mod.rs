//! The welcome's words, one table per language: each phrase with its
//! accented words in brackets and the person's first name as a placeholder.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum HeroWords {
        Start,
        Hello,
        Today,
        Next,
        Hands,
        Help,
        Label,
        Compose,
    }
}

impl Catalogue for HeroWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HeroWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<HeroWords>();
    }
}
