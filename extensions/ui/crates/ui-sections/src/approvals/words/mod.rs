//! Every sentence the Approvals section itself says, one table per language:
//! the failures it names and what a host cannot serve yet.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A sentence the Approvals section says.
    pub enum ApprovalsSay {
        WithheldHere,
        CanQueue,
        CanDetail,
        CanLasting,
        CanReason,
        Lapsed,
        Unreachable,
        Gone,
    }
}

impl Catalogue for ApprovalsSay {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
