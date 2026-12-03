//! The sign-in card's lapse and refusal words in English.

use super::PhoneSignInWords;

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
    }
}
