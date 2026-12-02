//! Every word the sign-in flow shows, so the view bodies hold none.

use super::{AddressProblem, PairingFault, SignInProblem, SyncCause};

mod key;
mod splash;
pub(crate) use key::{CANCEL, grouped};
pub(crate) use splash::{PITCH_HEAD, PITCH_LINES, brand_foot};

pub(crate) const FLOW: &str = "Sign in";
pub(crate) const WELCOME: &str = "Welcome to Enterprise Demo";
pub(crate) const WELCOME_BODY: &str =
    "Sign in to your organisation's instance to start a governed session.";
pub(crate) const BEGIN: &str = "Get started";
pub(crate) const INSTANCE: &str = "Your instance";
pub(crate) const ADDRESS: &str = "Instance address";
pub(crate) const ADDRESS_HINT: &str = "acme.systemprompt.io";
pub(crate) const ADDRESS_HELP: &str = "The address your administrator gave you.";
pub(crate) const KNOWN: &str = "Used on this device";
pub(crate) const CONTINUE: &str = "Continue";
pub(crate) const SUBMIT_KEYS: [&str; 1] = ["Enter"];
pub(crate) const CHECKING: &str = "Checking the instance";
pub(crate) const BROWSER: &str = "Sign in with your browser";
pub(crate) const OPEN_BROWSER: &str = "Open the browser";
pub(crate) const WAITING: &str = "Waiting for the browser";
pub(crate) const WAITING_BODY: &str =
    "Finish signing in on the page that opened. This window moves on by itself.";
pub(crate) const CODE: &str = "Your code";
pub(crate) const CODE_BODY: &str = "Enter this code on the sign-in page when it asks for one.";
pub(crate) const COPY: &str = "Copy the code";
pub(crate) const BACK: &str = "Back";
pub(crate) const SUCCESS: &str = "Signed in";
pub(crate) const OPEN_APP: &str = "Open Enterprise Demo";
pub(crate) const RETRY: &str = "Try again";
pub(crate) const OTHER: &str = "Use another instance";

#[must_use]
pub(crate) fn default_hint(address: &str) -> String {
    address.to_owned()
}

#[must_use]
pub(crate) fn browser_body(instance: &str) -> String {
    format!(
        "{instance} signs you in on a page in your browser, so your password never passes through this app."
    )
}

#[must_use]
pub(crate) fn success_body(instance: &str) -> String {
    format!("You are signed in to {instance}. Its policy now governs every session here.")
}

#[must_use]
pub(crate) const fn address_problem(problem: AddressProblem) -> &'static str {
    match problem {
        AddressProblem::Empty => "Enter an address, such as acme.systemprompt.io.",
        AddressProblem::NotAnInstance => {
            "No instance answers at this address. Check the spelling, or ask your administrator for it."
        },
    }
}

#[must_use]
pub(crate) fn problem(problem: &SignInProblem) -> (&'static str, String, &'static str) {
    match problem {
        SignInProblem::Unreachable { address } => (
            "Instance unreachable",
            format!("{address} did not answer"),
            "Check the address and your connection, then try again.",
        ),
        SignInProblem::Refused => (
            "Sign-in refused",
            "The instance did not accept this sign-in".to_owned(),
            "Try again, or ask your administrator to check your account.",
        ),
        SignInProblem::CodeExpired => (
            "Code expired",
            "The sign-in took longer than the code lasts".to_owned(),
            "Try again for a new code.",
        ),
        SignInProblem::Offline => (
            "Offline",
            "This device has no connection".to_owned(),
            "Connect to a network; the flow resumes when you try again.",
        ),
        SignInProblem::Incompatible => (
            "Update needed",
            "This app is older than the instance supports".to_owned(),
            "Install the newest version of this app, then sign in.",
        ),
        SignInProblem::RateLimited => (
            "Too many attempts",
            "The instance asked this device to wait".to_owned(),
            "Wait a minute, then try again.",
        ),
        SignInProblem::Insecure => (
            "Nowhere safe to keep the sign-in",
            "This device's secure store (the system keychain) is locked or unavailable".to_owned(),
            "Unlock or turn on the system keychain, then try again.",
        ),
        SignInProblem::NoHarnessHost => (
            "No desktop sign-in here",
            "This instance does not serve the desktop app".to_owned(),
            "Enter the address of an instance that does, or ask your administrator to enable it.",
        ),
        SignInProblem::NotEnabled => (
            "Not enabled for you",
            "This instance has not enabled the desktop app for your account".to_owned(),
            "Ask your administrator to enable it for you, then try again.",
        ),
        SignInProblem::Unexpected => (
            "Sign-in stopped",
            "The sign-in could not be kept on this device".to_owned(),
            "Try again; if it stops again, ask your administrator.",
        ),
        SignInProblem::CleartextRefused { address } => (
            "Unencrypted address refused",
            format!("{address} is a plain http address, which this app does not send a sign-in to"),
            "Enter the https address of the instance.",
        ),
        SignInProblem::CertificateRefused { address } => (
            "Certificate refused",
            format!("{address} presented a certificate this device does not trust"),
            "Check the address, or ask your administrator about the instance's certificate.",
        ),
        SignInProblem::UpdateFailed { reason } => (
            "Update stopped",
            reason.trim_end_matches('.').to_owned(),
            "If it stops again, ask your administrator for the update.",
        ),
    }
}

pub(crate) const CMD_BEGIN: &str = "Start signing in";
pub(crate) const CMD_SUBMIT: &str = "Check the instance address";
pub(crate) const CMD_CHOOSE: &str = "Sign in to the focused instance";
pub(crate) const CMD_BROWSER: &str = "Open the sign-in page";
pub(crate) const CMD_COPY: &str = "Copy the sign-in code";
pub(crate) const CMD_BACK: &str = "Go back a step";
pub(crate) const CMD_RETRY: &str = "Try signing in again";
pub(crate) const CMD_CONTINUE: &str = "Open the app";
pub(crate) const CMD_CHOOSE_BROWSER: &str = "Sign in with the browser";
pub(crate) const CMD_CHOOSE_PASSKEY: &str = "Sign in with a passkey";
pub(crate) const CMD_CHOOSE_PAIRING: &str = "Sign in with a pairing code";
pub(crate) const CMD_SCAN: &str = "Scan the pairing code";
pub(crate) const CMD_TYPE: &str = "Type the pairing code";
pub(crate) const CMD_SUBMIT_CODE: &str = "Check the pairing code";
pub(crate) const CMD_TRUST: &str = "Trust the instance's key";
pub(crate) const CMD_SIGN_OUT: &str = "Sign out";
pub(crate) const CMD_UPDATE: &str = "Get the app update";

pub(crate) const MANAGED: &str = "Your organisation's instance";
pub(crate) const MANAGED_BODY: &str =
    "Your organisation manages this device and has set the instance it signs in to.";
pub(crate) const RESTORING: &str = "Signing you back in";
pub(crate) const OPENING: &str = "Opening the sign-in";
pub(crate) const UPDATE: &str = "Get the update";
pub(crate) const UPDATE_TITLE: &str = "Update this app to sign in";
pub(crate) const UPDATING: &str = "Updating this app";
pub(crate) const THIS_APP: &str = "This app";
pub(crate) const INSTANCE_ACCEPTS: &str = "Instance accepts";
pub(crate) const CHECK_AGAIN: &str = "Check again";
pub(crate) const ASK_ADMIN: &str = "Ask your administrator for the update.";
pub(crate) const OPTIONS_BODY: &str =
    "Choose how to sign in. Your password never passes through this app.";
pub(crate) const PASSKEY: &str = "Use a passkey";
pub(crate) const PAIRING: &str = "Use a pairing code";
pub(crate) const PAIRING_TITLE: &str = "Pair this phone";
pub(crate) const CAMERA_BODY: &str =
    "The camera reads the pairing code your instance shows. Nothing it sees is kept or sent.";
pub(crate) const SCAN: &str = "Scan the code";
pub(crate) const SCAN_AGAIN: &str = "Try the camera again";
pub(crate) const TYPE_CODE: &str = "Type the code instead";
pub(crate) const SCANNING: &str = "The camera is open";
pub(crate) const SCANNING_BODY: &str = "Point it at the pairing code on your instance's page.";
pub(crate) const CAMERA_DENIED: &str = "Camera not allowed";
pub(crate) const CAMERA_DENIED_CAUSE: &str = "This app may not use the camera";
pub(crate) const CAMERA_DENIED_NEXT: &str =
    "Allow the camera in the system settings, or type the code.";
pub(crate) const CODE_FIELD: &str = "Pairing code";
pub(crate) const CODE_HINT: &str = "The code your instance shows, letters and digits.";
pub(crate) const CHECK_CODE: &str = "Check the code";
pub(crate) const CHECKING_CODE: &str = "Checking the code";
pub(crate) const KEY_TITLE: &str = "Trust this instance";
pub(crate) const KEY_CHANGED: &str = "The instance's key changed";
pub(crate) const KEY_CHANGED_CAUSE: &str = "This instance's signing key has changed, which can mean the instance was reinstalled or that something is intercepting it";
pub(crate) const KEY_CHANGED_NEXT: &str =
    "Trust it only if your administrator says the key was replaced.";
pub(crate) const OFFERED: &str = "Offered key";
pub(crate) const PINNED: &str = "Trusted key";
pub(crate) const TRUST: &str = "Trust";
pub(crate) const TRUST_NEW: &str = "Trust the new key";
pub(crate) const SIGN_OUT: &str = "Sign out";
pub(crate) const SYNC: &str = "Getting your policy";
pub(crate) const SYNC_FAILED: &str = "Policy not received";
pub(crate) const PIN_UNWRITABLE: &str = "Key not kept";
pub(crate) const BUILD_REFUSED: &str = "This app lacks features";
pub(crate) const SIGNED_OUT: &str = "You signed out. Sign in again to continue.";
pub(crate) const CREDENTIAL_REFUSED: &str =
    "The instance no longer accepts this phone's sign-in. Sign in again.";

#[must_use]
pub(crate) fn options(instance: &str) -> String {
    format!("Sign in to {instance}")
}

#[must_use]
pub(crate) fn restoring(instance: &str) -> String {
    format!("Restoring your session with {instance}.")
}

// Why: the app restarts on its own once the installer has the update, so
// the step says so rather than offer a button.
#[must_use]
pub fn updating(percent: Option<u8>) -> String {
    match percent {
        None => "Fetching the update from your instance. The app restarts on its own.".to_owned(),
        Some(percent) => {
            format!(
                "Downloading and checking the update ({percent}%). The app restarts on its own."
            )
        },
    }
}

#[must_use]
pub(crate) fn or_later(floor: &str) -> String {
    format!("{floor} or later")
}

#[must_use]
pub(crate) fn fact(label: &str, value: &str) -> String {
    format!("{label}: {value}")
}

#[must_use]
pub(crate) fn key_body(instance: &str) -> String {
    format!(
        "{instance} signs the policy it sends with this key. Trust it if it matches the fingerprint your administrator gave you."
    )
}

#[must_use]
pub(crate) fn key_line(which: &str, fingerprint: &str) -> String {
    format!("{which}: {}", grouped(fingerprint))
}

#[must_use]
pub(crate) fn syncing(instance: &str) -> String {
    format!("Fetching {instance}'s policy for this phone.")
}

#[must_use]
pub(crate) fn build_refused(instance: &str, missing: &[String]) -> String {
    format!(
        "{instance} requires features this build does not include: {}",
        missing.join(", ")
    )
}

pub(crate) const BUILD_REFUSED_NEXT: &str =
    "Install the build your administrator offers, then sign in.";
pub(crate) const PIN_UNWRITABLE_CAUSE: &str =
    "This device could not store the trusted key in its secure store";
pub(crate) const PIN_UNWRITABLE_NEXT: &str = "Unlock or turn on the secure store, then try again.";

#[must_use]
pub(crate) const fn sync_cause(cause: SyncCause) -> (&'static str, &'static str) {
    match cause {
        SyncCause::Unreachable => (
            "The instance did not answer",
            "Check your connection, then try again.",
        ),
        SyncCause::BadSignature => (
            "The policy's signature did not match the trusted key",
            "Try again; if it fails again, ask your administrator.",
        ),
        SyncCause::Incompatible => (
            "The policy is in a form this app cannot read",
            "Update the app, then try again.",
        ),
        SyncCause::Refused => (
            "The instance refused this phone's request",
            "Sign out and in again, or ask your administrator.",
        ),
        SyncCause::Service => (
            "The instance could not say which features it admits",
            "Try again shortly.",
        ),
        SyncCause::PinUnreadable => (
            "The trusted key could not be read from the secure store",
            "Unlock the device, then try again.",
        ),
    }
}

#[must_use]
pub(crate) fn pairing_fault(fault: PairingFault) -> String {
    match fault {
        PairingFault::Wrong => {
            "The instance does not know this code. Check it and try again.".to_owned()
        },
        PairingFault::Expired => {
            "This code has expired. Ask your instance for a new one.".to_owned()
        },
        PairingFault::RateLimited {
            wait_secs: Some(secs),
        } => {
            format!("Too many attempts. Wait {secs} seconds, then try again.")
        },
        PairingFault::RateLimited { wait_secs: None } => {
            "Too many attempts. Wait a minute, then try again.".to_owned()
        },
    }
}
