//! The row editor's words, one table per language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// The words a row editor draws and names its controls with.
    pub(crate) enum RowWords {
        Add,
        AddServer,
        AddVariable,
        Item,
        ServerName,
        ServerUrl,
        VariableName,
        VariableValue,
        Remove,
        Repeated,
        Full,
        EmptyList,
        EmptyServers,
        EmptyVariables,
    }
}

impl Catalogue for RowWords {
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
        crate::locale::parity::assert_parity::<super::RowWords>();
    }
}
