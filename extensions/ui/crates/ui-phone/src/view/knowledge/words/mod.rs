//! Every word the phone's knowledge pages show, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum PhoneKnowledgeWords {
        Title,
        Spaces,
        Loading,
        NoSpaces,
        Empty,
        Failed,
        NotHere,
        Retry,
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
        NewPage,
        PageTitle,
        NeedTitle,
        Create,
        EditPage,
        Body,
        Save,
        Bin,
        BinAsk,
        BinBody,
        Cancel,
        Actions,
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
