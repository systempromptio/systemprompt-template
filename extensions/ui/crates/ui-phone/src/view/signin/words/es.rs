//! The sign-in card's lapse and refusal words in Spanish.

use super::PhoneSignInWords;

#[must_use]
pub(super) const fn text(key: PhoneSignInWords) -> &'static str {
    match key {
        PhoneSignInWords::LapsedTitle => "La sesión terminó",
        PhoneSignInWords::LapsedBody => {
            "{{instance}} cerró la sesión de este teléfono. Vuelve a iniciar sesión para continuar."
        },
        PhoneSignInWords::SignInAgain => "Volver a iniciar sesión",
        PhoneSignInWords::OtherInstance => "Usar otra instancia",
        PhoneSignInWords::DeniedTitle => "Esta cuenta no puede iniciar sesión aquí",
        PhoneSignInWords::DeniedBody => {
            "{{instance}} rechazó el inicio de sesión. Pide acceso a tu administrador."
        },
    }
}
