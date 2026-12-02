//! The reorderable list's words, one table per language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// The words a reorderable list names its moves with.
    pub(crate) enum DragWords {
        MoveMenu,
        MoveUp,
        MoveDown,
        MoveLeft,
        MoveRight,
        MoveFirst,
        MoveLast,
        Hint,
        Empty,
    }
}

impl Catalogue for DragWords {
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
        crate::locale::parity::assert_parity::<super::DragWords>();
    }
}
