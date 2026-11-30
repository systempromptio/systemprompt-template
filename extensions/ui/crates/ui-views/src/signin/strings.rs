//! Every word the sign-in flow shows, so the view bodies hold none.

use super::{AddressProblem, SignInProblem};

pub const FLOW: &str = "Sign in";
pub const WELCOME: &str = "Welcome to Enterprise Demo";
pub const WELCOME_BODY: &str =
    "Sign in to your organisation's instance to start a governed session.";
pub const BEGIN: &str = "Get started";
pub const INSTANCE: &str = "Your instance";
pub const INSTANCE_BODY: &str =
    "Enter the address your administrator gave you, or pick one you used before.";
pub const ADDRESS: &str = "Instance address";
pub const ADDRESS_HINT: &str = "acme.systemprompt.io";
pub const ADDRESS_HELP: &str =
    "The web address of your organisation's instance, as your administrator gave it.";
pub const KNOWN: &str = "Used on this device";
pub const CONTINUE: &str = "Continue";
pub const CHECKING: &str = "Checking the instance";
pub const BROWSER: &str = "Sign in with your browser";
pub const OPEN_BROWSER: &str = "Open the browser";
pub const WAITING: &str = "Waiting for the browser";
pub const WAITING_BODY: &str =
    "Finish signing in on the page that opened. This window moves on by itself.";
pub const CODE: &str = "Your code";
pub const CODE_BODY: &str = "Enter this code on the sign-in page when it asks for one.";
pub const COPY: &str = "Copy the code";
pub const BACK: &str = "Back";
pub const SUCCESS: &str = "Signed in";
pub const OPEN_APP: &str = "Open Enterprise Demo";
pub const RETRY: &str = "Try again";
pub const OTHER: &str = "Use another instance";

// Why: a brand with a default instance offers it as the field's suggestion;
// one without leaves the field empty with the example above.
#[must_use]
pub fn default_hint(address: &str) -> String {
    address.to_owned()
}

#[must_use]
pub fn browser_body(instance: &str) -> String {
    format!(
        "{instance} signs you in on a page in your browser, so your password never passes through this app."
    )
}

#[must_use]
pub fn success_body(instance: &str) -> String {
    format!("You are signed in to {instance}. Its policy now governs every session here.")
}

#[must_use]
pub const fn address_problem(problem: AddressProblem) -> &'static str {
    match problem {
        AddressProblem::Empty => "Enter an address, such as acme.systemprompt.io.",
        AddressProblem::NotAnInstance => {
            "No instance answers at this address. Check the spelling, or ask your administrator for it."
        },
    }
}

// Why: a failure is said as its title, its cause and its next step.
#[must_use]
pub fn problem(problem: &SignInProblem) -> (&'static str, String, &'static str) {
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
            "The instance needs a newer version of this app".to_owned(),
            "Install the update your administrator offers, then sign in.",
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
    }
}

pub const CMD_BEGIN: &str = "Start signing in";
pub const CMD_SUBMIT: &str = "Check the instance address";
pub const CMD_CHOOSE: &str = "Sign in to the focused instance";
pub const CMD_BROWSER: &str = "Open the sign-in page";
pub const CMD_COPY: &str = "Copy the sign-in code";
pub const CMD_BACK: &str = "Go back a step";
pub const CMD_RETRY: &str = "Try signing in again";
pub const CMD_CONTINUE: &str = "Open the app";
