//! The sign-in card's lapse and refusal words in French.

use super::PhoneSignInWords;

#[must_use]
pub(super) const fn text(key: PhoneSignInWords) -> &'static str {
    match key {
        PhoneSignInWords::LapsedTitle => "La session a pris fin",
        PhoneSignInWords::LapsedBody => {
            "{{instance}} a mis fin à la connexion de ce téléphone. Reconnectez-vous pour continuer."
        },
        PhoneSignInWords::SignInAgain => "Se reconnecter",
        PhoneSignInWords::OtherInstance => "Utiliser une autre instance",
        PhoneSignInWords::DeniedTitle => "Ce compte ne peut pas se connecter ici",
        PhoneSignInWords::DeniedBody => {
            "{{instance}} a refusé la connexion. Demandez l'accès à votre administrateur."
        },
    }
}
