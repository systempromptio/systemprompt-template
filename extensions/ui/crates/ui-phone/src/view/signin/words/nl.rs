//! The sign-in card's lapse and refusal words in Dutch.

use super::PhoneSignInWords;

#[must_use]
pub(super) const fn text(key: PhoneSignInWords) -> &'static str {
    match key {
        PhoneSignInWords::LapsedTitle => "De sessie is beëindigd",
        PhoneSignInWords::LapsedBody => {
            "{{instance}} heeft de aanmelding van deze telefoon beëindigd. Meld je opnieuw aan om verder te gaan."
        },
        PhoneSignInWords::SignInAgain => "Opnieuw aanmelden",
        PhoneSignInWords::OtherInstance => "Andere instantie gebruiken",
        PhoneSignInWords::DeniedTitle => "Dit account kan hier niet aanmelden",
        PhoneSignInWords::DeniedBody => {
            "{{instance}} heeft de aanmelding geweigerd. Vraag je beheerder om toegang."
        },
    }
}
