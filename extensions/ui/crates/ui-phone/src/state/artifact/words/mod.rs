//! The words the phone itself adds to Artifacts, one table per language.
//!
//! Why a session artifact's content is on the computer, why Keep and Pin
//! wait there, and the approval sheet's title, body and two answers.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub enum ArtifactPhoneSay {
        OnComputer,
        KeepHere,
        PinHere,
        SheetTitle,
        SheetBody,
        Allow,
        Deny,
        Version,
    }
}

impl Catalogue for ArtifactPhoneSay {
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
    use super::ArtifactPhoneSay;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ArtifactPhoneSay>();
    }
}
