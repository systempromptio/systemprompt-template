//! The words of the sidebar's foot: the status pill's states, the release
//! track's tag and the status simulator's refusal in a release build.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum FootWords {
        StatusPill,
        Install,
        Downloading,
        Connected,
        Canary,
        Dev,
        PreviewWithheld,
        SignInAgain,
        Expiring,
        Unreachable,
        PreviewCommand,
        PreviewNow,
        PreviewOff,
        PreviewSimulated,
        StateAccount,
        StateInstall,
        StateDownloading,
        StateConnected,
        StateQuiet,
    }
}

impl Catalogue for FootWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
