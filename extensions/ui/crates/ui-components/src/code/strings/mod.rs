//! The code block's words: its name and its copy button's, one table per
//! language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// The words a code block names itself and its copy button with.
    pub enum CodeWords {
        Code,
        CodeIn,
        Copy,
        Copied,
    }
}

impl Catalogue for CodeWords {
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
    use super::CodeWords;
    use crate::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<CodeWords>();
    }
}
