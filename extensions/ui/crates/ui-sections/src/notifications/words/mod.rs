//! Every sentence the Notifications section itself says, one table per
//! language: the failures it names and what a host cannot serve yet.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A sentence the Notifications section says.
    pub enum NoticesSay {
        NotServed,
        Disabled,
        Unreachable,
        RateLimited,
        Declined,
        HostWithheld,
        Unreadable,
        Gone,
        Elsewhere,
        WithheldHere,
        CanFeed,
        CanOlder,
        CanAccess,
        CanPush,
        CanPushSettings,
    }
}

impl Catalogue for NoticesSay {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
