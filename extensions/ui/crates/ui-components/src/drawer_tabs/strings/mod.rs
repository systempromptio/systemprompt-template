//! The tabbed drawer's words, one table per language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// The words a tabbed side drawer names its tabs and itself with.
    pub(crate) enum DrawerWords {
        Info,
        Comments,
        Versions,
        Proposals,
        LinkedChats,
        Drawer,
        Tabs,
    }
}

impl Catalogue for DrawerWords {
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
        crate::locale::parity::assert_parity::<super::DrawerWords>();
    }
}
