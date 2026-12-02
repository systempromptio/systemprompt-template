//! The date-time input's words, one table per language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// The words a date-time input names its parts and problems with.
    pub(crate) enum DateWords {
        Year,
        Month,
        Day,
        Hour,
        Minute,
        Zone,
        Said,
        Skipped,
        BeforeMin,
        AfterMax,
        UnknownZone,
    }
}

impl Catalogue for DateWords {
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
    #[test]
    fn every_language_answers_every_word() {
        crate::locale::parity::assert_parity::<super::DateWords>();
    }
}
