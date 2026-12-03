//! The sign-in holds' words and the flow's command names in English.

use super::HoldWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: HoldWords) -> &'static str {
    match key {
        HoldWords::CmdBegin => "Start signing in",
        HoldWords::CmdSubmit => "Check the instance address",
        HoldWords::CmdChoose => "Sign in to the focused instance",
        HoldWords::CmdBrowser => "Open the sign-in page",
        HoldWords::CmdCopy => "Copy the sign-in code",
        HoldWords::CmdBack => "Go back a step",
        HoldWords::CmdRetry => "Try signing in again",
        HoldWords::CmdContinue => "Open the app",
        HoldWords::CmdChooseBrowser => "Sign in with the browser",
        HoldWords::CmdChoosePasskey => "Sign in with a passkey",
        HoldWords::CmdChoosePairing => "Sign in with a pairing code",
        HoldWords::CmdScan => "Scan the pairing code",
        HoldWords::CmdType => "Type the pairing code",
        HoldWords::CmdSubmitCode => "Check the pairing code",
        HoldWords::CmdTrust => "Trust the instance's key",
        HoldWords::CmdSignOut => "Sign out",
        HoldWords::CmdUpdate => "Get the app update",
        HoldWords::CmdCancel => "Cancel the browser sign-in",
        HoldWords::CmdFinish => "Finish with this instance",
        HoldWords::Managed => "Your organisation's instance",
        HoldWords::ManagedBody => {
            "Your organisation manages this device and has set the instance it signs in to."
        },
        HoldWords::Restoring => "Signing you back in",
        HoldWords::Opening => "Opening the sign-in",
        HoldWords::OptionsBody => {
            "Choose how to sign in. Your password never passes through this app."
        },
        HoldWords::Passkey => "Use a passkey",
        HoldWords::Pairing => "Use a pairing code",
        HoldWords::PairingTitle => "Pair this phone",
        HoldWords::CameraBody => {
            "The camera reads the pairing code your instance shows. Nothing it sees is kept or sent."
        },
        HoldWords::Scan => "Scan the code",
        HoldWords::ScanAgain => "Try the camera again",
        HoldWords::TypeCode => "Type the code instead",
        HoldWords::Scanning => "The camera is open",
        HoldWords::ScanningBody => "Point it at the pairing code on your instance's page.",
        HoldWords::CameraDenied => "Camera not allowed",
        HoldWords::CameraDeniedCause => "This app may not use the camera",
        HoldWords::CameraDeniedNext => "Allow the camera in the system settings, or type the code.",
        HoldWords::CodeField => "Pairing code",
        HoldWords::CodeHint => "The code your instance shows, letters and digits.",
        HoldWords::CheckCode => "Check the code",
        HoldWords::CheckingCode => "Checking the code",
        HoldWords::KeyTitle => "Trust this instance",
        HoldWords::KeyChanged => "The instance's key changed",
        HoldWords::KeyChangedCause => {
            "This instance's signing key has changed, which can mean the instance was reinstalled or that something is intercepting it"
        },
        HoldWords::KeyChangedNext => {
            "Trust it only if your administrator says the key was replaced."
        },
        HoldWords::Offered => "Offered key",
        HoldWords::Pinned => "Trusted key",
        HoldWords::Trust => "Trust",
        HoldWords::TrustNew => "Trust the new key",
        HoldWords::SignOut => "Sign out",
        HoldWords::Sync => "Getting your policy",
        HoldWords::SyncFailed => "Policy not received",
        HoldWords::PinUnwritable => "Key not kept",
        HoldWords::BuildRefused => "This app lacks features",
        HoldWords::SignedOut => "You signed out. Sign in again to continue.",
        HoldWords::CredentialRefused => {
            "The instance no longer accepts this phone's sign-in. Sign in again."
        },
        HoldWords::Options => "Sign in to {{instance}}",
        HoldWords::RestoringBody => "Restoring your session with {{instance}}.",
        HoldWords::KeyBody => {
            "{{instance}} signs the policy it sends with this key. Trust it if it matches the fingerprint your administrator gave you."
        },
        HoldWords::KeyLine => "{{which}}: {{fingerprint}}",
        HoldWords::Syncing => "Fetching {{instance}}'s policy for this phone.",
        HoldWords::BuildRefusedBody => {
            "{{instance}} requires features this build does not include: {{missing}}"
        },
        HoldWords::BuildRefusedNext => "Install the build your administrator offers, then sign in.",
        HoldWords::PinUnwritableCause => {
            "This device could not store the trusted key in its secure store"
        },
        HoldWords::PinUnwritableNext => "Unlock or turn on the secure store, then try again.",
        HoldWords::SyncUnreachable => "The instance did not answer",
        HoldWords::SyncUnreachableNext => "Check your connection, then try again.",
        HoldWords::SyncBadSignature => "The policy's signature did not match the trusted key",
        HoldWords::SyncBadSignatureNext => "Try again; if it fails again, ask your administrator.",
        HoldWords::SyncIncompatible => "The policy is in a form this app cannot read",
        HoldWords::SyncIncompatibleNext => "Update the app, then try again.",
        HoldWords::SyncRefused => "The instance refused this phone's request",
        HoldWords::SyncRefusedNext => "Sign out and in again, or ask your administrator.",
        HoldWords::SyncService => "The instance could not say which features it admits",
        HoldWords::SyncServiceNext => "Try again shortly.",
        HoldWords::SyncPinUnreadable => "The trusted key could not be read from the secure store",
        HoldWords::SyncPinUnreadableNext => "Unlock the device, then try again.",
        HoldWords::PairingWrong => "The instance does not know this code. Check it and try again.",
        HoldWords::PairingExpired => "This code has expired. Ask your instance for a new one.",
        HoldWords::PairingWaitOne => "Too many attempts. Wait {{count}} second, then try again.",
        HoldWords::PairingWaitOther => "Too many attempts. Wait {{count}} seconds, then try again.",
        HoldWords::PairingWaitMinute => "Too many attempts. Wait a minute, then try again.",
    }
}
