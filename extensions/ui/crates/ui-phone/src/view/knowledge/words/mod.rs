//! Every word the phone's knowledge pages show, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the phone's knowledge pages draw.
    pub(crate) enum PhoneKnowledgeWords {
        Title,
        Spaces,
        Loading,
        NoSpaces,
        Empty,
        Failed,
        Retry,
        NotOffered,
        Up,
        SpaceKind,
        DocumentKind,
        HasPages,
        ReadThis,
        Search,
        Searching,
        SearchFailed,
        NoHits,
        TextOnly,
        Results,
        Answer,
        Asking,
        NotFound,
        AnswerFailed,
        Source,
        Opening,
        OpenFailed,
        BodyEmpty,
        Language,
        ReadOnly,
    }
}

impl Catalogue for PhoneKnowledgeWords {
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
    use super::PhoneKnowledgeWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<PhoneKnowledgeWords>();
    }
}
