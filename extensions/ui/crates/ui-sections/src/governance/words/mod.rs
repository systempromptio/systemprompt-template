//! Every sentence the Governance section itself says, one table per
//! language: the failures it names and what a host cannot serve yet.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A sentence the Governance section says.
    pub enum GovernanceSay {
        SignIn,
        Forbidden,
        Policy,
        NotServed,
        Limit,
        TooOld,
        Unreachable,
        Unreadable,
        Status,
        SettingsUnreadable,
        SettingsInvalid,
        WithheldHere,
        CanDecisions,
        CanRules,
        CanAccess,
    }
}

impl Catalogue for GovernanceSay {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
