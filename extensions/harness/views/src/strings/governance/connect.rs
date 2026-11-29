//! The English text of the Add instance dialog and of each sign-in outcome.

use systemprompt_device::view::{SignInFailure, SignInOutcome};

use super::INSECURE_STORAGE;

pub(crate) const CONNECT_TITLE: &str = "Add instance";
pub(crate) const CONNECT_URL_LABEL: &str = "Instance address";
pub(crate) const CONNECT_URL_PLACEHOLDER: &str = "https://instance.example.com";
pub(crate) const CONNECT_TOKEN_LABEL: &str = "Personal access token";
pub(crate) const CONNECT_TOKEN_HINT: &str =
    "Only if your administrator gave you one. Leave empty to use the browser.";
pub(crate) const CONNECT_KEEP: &str = "Keep me signed in on this device";
pub(crate) const CONNECT_BROWSER: &str = "Sign in with browser";
pub(crate) const CONNECT_TOKEN: &str = "Sign in with token";
pub(crate) const CONNECT_WAITING: &str =
    "Finish signing in in your browser. This window updates by itself.";
pub(crate) const CONNECT_WORKING: &str = "Signing in…";
pub(crate) const CONNECT_URL_MISSING: &str = "Enter the instance's address.";
pub(crate) const CONNECT_DONE: &str = "Signed in. Make the instance active to use it.";

pub(crate) const fn sign_in_outcome(outcome: SignInOutcome) -> &'static str {
    match outcome {
        SignInOutcome::SignedIn => CONNECT_DONE,
        SignInOutcome::Cancelled => "Sign-in was cancelled.",
        SignInOutcome::Denied => "Sign-in was denied on the instance's page.",
        SignInOutcome::Expired => "Sign-in took too long. Try again.",
        SignInOutcome::Failed(SignInFailure::Unreachable) => {
            "The instance could not be reached. Check the address."
        },
        SignInOutcome::Failed(SignInFailure::Refused) => "The instance refused the token or code.",
        SignInOutcome::Failed(SignInFailure::RateLimited) => {
            "Too many attempts. Wait a moment and try again."
        },
        SignInOutcome::Failed(SignInFailure::Incompatible) => {
            "That address is not a supported instance."
        },
        SignInOutcome::Failed(SignInFailure::Insecure) => INSECURE_STORAGE,
        SignInOutcome::Failed(SignInFailure::Failed) => "Sign-in failed. Try again.",
    }
}
