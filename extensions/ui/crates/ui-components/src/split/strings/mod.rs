//! The split layout's words: its side panes and their dividers, one table per
//! language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// The words a split layout names its side panes and their dividers with.
    pub enum SplitWords {
        Sidebar,
        Inspector,
        ResizeSidebar,
        ResizeInspector,
    }
}

impl Catalogue for SplitWords {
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
    use super::SplitWords;
    use crate::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<SplitWords>();
    }
}
