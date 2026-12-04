//! The sign-in card's words for a lapsed or refused sign-in, one table per
//! language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum PhoneSignInWords {
        LapsedTitle,
        LapsedBody,
        SignInAgain,
        OtherInstance,
        DeniedTitle,
        DeniedBody,
        SignIn,
        TypeAddress,
        InstanceAddress,
        Continue,
        Managed,
        Stopped,
        PairingCode,
        TypeCodeInstead,
        EnterPairingCode,
        CameraReason,
        UseCamera,
        PointCamera,
        Scanning,
        CameraOff,
        TypeShownCode,
        Back,
        OpenDevices,
        ScanCode,
        ContinueInBrowser,
        UsePairingCode,
        SignInTo,
        ChooseHow,
        FinishInBrowser,
        BrowserBody,
        WaitingBrowser,
        OpenBrowserAgain,
        SigningInAgain,
        RestoringBody,
        Restoring,
        SignOut,
        NotSecureTitle,
        NotSecureBody,
        OtherAddress,
        CertificateTitle,
        CertificateBody,
        TryAgain,
        TooOld,
        Missing,
        CannotSignInHere,
        WorkspaceNotLoaded,
        FirstSyncFailed,
        NotAvailable,
        PhoneCannot,
        AskOrSupported,
        GettingWorkspace,
        ReadingAllowed,
        Syncing,
        Dismiss,
        TrustTitle,
        KeyChanged,
        KeyChangedCause,
        KeyChangedNext,
        OfferedKey,
        TrustedKey,
        KeyBody,
        Trust,
        Cancel,
        TrustNewKey,
        UpdateTitle,
        ThisApp,
        Accepts,
        GetUpdate,
        AskForUpdate,
        CheckAgain,
        UpdateBodyUnnamed,
        UpdateBody,
        OrLater,
        NamedValue,
    }
}

impl Catalogue for PhoneSignInWords {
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
    use super::PhoneSignInWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<PhoneSignInWords>();
    }
}
