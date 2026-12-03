//! The page scaffold's words: its regions, its states and the next step
//! each state offers, one table per language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// The words a page names its regions and states with.
    pub enum PageWords {
        Loading,
        Actions,
        Toolbar,
        List,
        Detail,
        FailedNext,
        Refused,
        RefusedNext,
    }
}

impl Catalogue for PageWords {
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
    use super::PageWords;
    use crate::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<PageWords>();
    }
}
