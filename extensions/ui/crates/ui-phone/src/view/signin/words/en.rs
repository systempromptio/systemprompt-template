//! The sign-in card's lapse and refusal words in English.

use super::PhoneSignInWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: PhoneSignInWords) -> &'static str {
    match key {
        PhoneSignInWords::LapsedTitle => "The session ended",
        PhoneSignInWords::LapsedBody => {
            "{{instance}} ended this phone's sign-in. Sign in again to carry on."
        },
        PhoneSignInWords::SignInAgain => "Sign in again",
        PhoneSignInWords::OtherInstance => "Use another instance",
        PhoneSignInWords::DeniedTitle => "This account cannot sign in here",
        PhoneSignInWords::DeniedBody => {
            "{{instance}} refused the sign-in. Ask your administrator for access."
        },
        PhoneSignInWords::SignIn => "Sign in",
        PhoneSignInWords::TypeAddress => "Type the address of your organisation's instance.",
        PhoneSignInWords::InstanceAddress => "Instance address",
        PhoneSignInWords::Continue => "Continue",
        PhoneSignInWords::Managed => {
            "Your organisation manages this phone. It signs in to {{address}}."
        },
        PhoneSignInWords::Stopped => "Sign-in stopped",
        PhoneSignInWords::PairingCode => "Pairing code",
        PhoneSignInWords::TypeCodeInstead => "Type the code instead",
        PhoneSignInWords::EnterPairingCode => "Enter the pairing code",
        PhoneSignInWords::CameraReason => {
            "The camera reads the code your computer shows. Nothing else it sees is kept."
        },
        PhoneSignInWords::UseCamera => "Use the camera",
        PhoneSignInWords::PointCamera => "Point the camera at the code on your computer.",
        PhoneSignInWords::Scanning => "Scanning",
        PhoneSignInWords::CameraOff => "The camera is off for this app",
        PhoneSignInWords::TypeShownCode => "Type the code your computer shows instead.",
        PhoneSignInWords::Back => "Back",
        PhoneSignInWords::OpenDevices => {
            "On your computer, open Devices on the instance, then type or scan the code it shows."
        },
        PhoneSignInWords::ScanCode => "Scan the code",
        PhoneSignInWords::ContinueInBrowser => "Continue in the browser",
        PhoneSignInWords::UsePairingCode => "Use a pairing code",
        PhoneSignInWords::SignInTo => "Sign in to {{instance}}",
        PhoneSignInWords::ChooseHow => "Choose how to sign in.",
        PhoneSignInWords::FinishInBrowser => "Finish in the browser",
        PhoneSignInWords::BrowserBody => {
            "Sign in to {{instance}} in the browser sheet. This screen goes on when it returns."
        },
        PhoneSignInWords::WaitingBrowser => "Waiting for the browser",
        PhoneSignInWords::OpenBrowserAgain => "Open the browser again",
        PhoneSignInWords::SigningInAgain => "Signing you in again",
        PhoneSignInWords::RestoringBody => "Opening the sign-in to {{instance}} this phone keeps.",
        PhoneSignInWords::Restoring => "Restoring the sign-in",
        PhoneSignInWords::SignOut => "Sign out",
        PhoneSignInWords::NotSecureTitle => "This address is not secure",
        PhoneSignInWords::NotSecureBody => {
            "{{address}} uses plain HTTP, which this app does not allow. Use the instance's https address."
        },
        PhoneSignInWords::OtherAddress => "Use another address",
        PhoneSignInWords::CertificateTitle => "The instance's certificate was refused",
        PhoneSignInWords::CertificateBody => {
            "This phone does not trust the certificate {{address}} presents. Ask your administrator, then try again."
        },
        PhoneSignInWords::TryAgain => "Try again",
        PhoneSignInWords::TooOld => {
            "This app is too old for the instance. Update the app, then sign in."
        },
        PhoneSignInWords::Missing => {
            "This app does not have what the instance needs on the phone: {{missing}}. Update the app, then sign in."
        },
        PhoneSignInWords::CannotSignInHere => "This app cannot sign in here",
        PhoneSignInWords::WorkspaceNotLoaded => "Your workspace did not load",
        PhoneSignInWords::FirstSyncFailed => "The first sync failed",
        PhoneSignInWords::NotAvailable => "Sign-in is not available",
        PhoneSignInWords::PhoneCannot => "This phone cannot sign in",
        PhoneSignInWords::AskOrSupported => "Ask your administrator, or use a supported device.",
        PhoneSignInWords::GettingWorkspace => "Getting your workspace",
        PhoneSignInWords::ReadingAllowed => "Reading what this instance lets you do on the phone.",
        PhoneSignInWords::Syncing => "Syncing",
        PhoneSignInWords::Dismiss => "Dismiss",
        PhoneSignInWords::TrustTitle => "Trust this instance",
        PhoneSignInWords::KeyChanged => "The instance's key changed",
        PhoneSignInWords::KeyChangedCause => {
            "This instance's signing key has changed, which can mean the instance was reinstalled or that something is intercepting it."
        },
        PhoneSignInWords::KeyChangedNext => {
            "Trust it only if your administrator says the key was replaced."
        },
        PhoneSignInWords::OfferedKey => "Offered key",
        PhoneSignInWords::TrustedKey => "Trusted key",
        PhoneSignInWords::KeyBody => {
            "{{instance}} signs the policy it sends with this key. Trust it if it matches the fingerprint your administrator gave you."
        },
        PhoneSignInWords::Trust => "Trust",
        PhoneSignInWords::Cancel => "Cancel",
        PhoneSignInWords::TrustNewKey => "Trust the new key",
        PhoneSignInWords::UpdateTitle => "Update this app to sign in",
        PhoneSignInWords::ThisApp => "This app",
        PhoneSignInWords::Accepts => "The instance accepts",
        PhoneSignInWords::GetUpdate => "Get the update",
        PhoneSignInWords::AskForUpdate => "Ask your administrator for the update.",
        PhoneSignInWords::CheckAgain => "Check again",
        PhoneSignInWords::UpdateBodyUnnamed => "This instance needs a newer version of this app.",
        PhoneSignInWords::UpdateBody => "{{instance}} needs a newer version of this app.",
        PhoneSignInWords::OrLater => "{{floor}} or later",
        PhoneSignInWords::NamedValue => "{{name}}: {{value}}",
    }
}
