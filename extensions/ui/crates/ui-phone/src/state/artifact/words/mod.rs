//! The words the phone itself adds to Artifacts, one table per language.
//!
//! Why a session artifact's content is on the computer, why Keep and Pin
//! wait there, the approval sheet's title, body and two answers, and why an
//! edit or a listing was refused (the phone's session writes as an app, an
//! ended sign-in, a conversation the instance does not know).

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
        EditOnComputer,
        SignInAgain,
        UnknownContext,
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
