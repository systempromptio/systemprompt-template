//! The sign-in card's words for a lapsed or refused sign-in, one table per
//! language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the phone's lapsed and refused sign-in steps draw.
    pub(crate) enum PhoneSignInWords {
        LapsedTitle,
        LapsedBody,
        SignInAgain,
        OtherInstance,
        DeniedTitle,
        DeniedBody,
    }
}

impl Catalogue for PhoneSignInWords {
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
    use super::PhoneSignInWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<PhoneSignInWords>();
    }
}
