//! Every word the Governance cards draw, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence of the Governance cards.
    pub enum CardWords {
        Filter,
        FilterAll,
        FilterAllowed,
        FilterDenied,
        FilterTitle,
        Today,
        Yesterday,
        Earlier,
        Allowed,
        Warned,
        Asked,
        Denied,
        Pending,
        Loading,
        EmptyTitle,
        EmptyNext,
        NoMatch,
        Unavailable,
        NotHere,
        Retry,
        Refresh,
        More,
        StaleSince,
        NotDone,
        FactOutcome,
        FactTool,
        FactSubject,
        FactPolicy,
        FactReason,
        FactSource,
        FactWhen,
        FactSession,
        FactTrace,
        Gone,
        RowSaid,
        Decisions,
    }
}

impl Catalogue for CardWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
