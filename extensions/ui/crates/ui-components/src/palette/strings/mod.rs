//! The command palette's words: its search, its empty line and its key
//! hints, one table per language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// The words a command palette draws: its search, its empty line and its key hints.
    pub enum PaletteWords {
        Search,
        NoMatch,
        Run,
        Move,
        Close,
    }
}

impl Catalogue for PaletteWords {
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
    use super::PaletteWords;
    use crate::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<PaletteWords>();
    }
}
