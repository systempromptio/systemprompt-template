//! The block editor's words, one table per language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// A word the block editor draws or announces.
    pub(crate) enum EditorWords {
        Document,
        Cell,
        Divider,
        PageBreak,
        Image,
        ImageAlt,
        Opaque,
        Todo,
        Done,
        Empty,
    }
}

impl Catalogue for EditorWords {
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
        crate::locale::parity::assert_parity::<super::EditorWords>();
    }
}
