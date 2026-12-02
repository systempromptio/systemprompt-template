//! The mention field's words: the picker's name, the agent's row and the note
//! shown where a person may only read, one table per language.

use crate::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// The words a mention field draws.
    pub enum MentionWords {
        Agent,
        AgentHint,
        List,
        ReadOnly,
    }
}

impl Catalogue for MentionWords {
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
    use super::MentionWords;
    use crate::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<MentionWords>();
    }
}
