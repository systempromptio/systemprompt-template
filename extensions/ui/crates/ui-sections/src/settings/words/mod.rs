//! What the Settings section itself says, in every language: its pages'
//! names, the device it is on, and why a request did not go through. The
//! views' own labels are theirs.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub enum SettingsSay {
        SecAccount,
        SecModels,
        SecAgents,
        SecServers,
        SecPermissions,
        SecAppearance,
        SecNotifications,
        SecShortcuts,
        SecUpdates,
        SecAbout,
        ThisWindow,
        ThisPhone,
        NoModels,
        NoDefaultModel,
        NoAgents,
        NoDefaultAgent,
        NoServers,
        NoPolicy,
        NoApprovalDefault,
        NoScheme,
        NoColourTheme,
        NoTextSize,
        NoMotion,
        NoLanguage,
        NoPush,
        NoCategories,
        NoInstances,
        NoAddInstance,
        NoClipboard,
        NoLicences,
        NoStore,
        Offline,
        SignedOut,
        NotKept,
        BadAddress,
        NoInstance,
        SignOutFailed,
        DeviceRefused,
        Unread,
        NotSaved,
        NotCopied,
        NotOpened,
        NotAllowed,
        Diagnostics,
    }
}

impl Catalogue for SettingsSay {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
