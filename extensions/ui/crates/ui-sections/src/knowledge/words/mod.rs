//! Every sentence the knowledge section itself says, one table per language:
//! the failures it names, what a host cannot serve yet and what was done.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A sentence the knowledge section says.
    pub enum KnowledgeSay {
        WithheldHere,
        CanRead,
        CanChange,
        SignIn,
        Forbidden,
        NotFound,
        Conflict,
        Taken,
        Invalid,
        SearchOff,
        Unreachable,
        Unexpected,
        DidCreate,
        DidSave,
        DidBin,
    }
}

impl Catalogue for KnowledgeSay {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
