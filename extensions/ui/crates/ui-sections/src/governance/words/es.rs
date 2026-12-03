//! What the Governance section says in Spanish.

use super::GovernanceSay;

#[must_use]
pub(super) const fn text(key: GovernanceSay) -> &'static str {
    match key {
        GovernanceSay::SignIn => "Vuelve a iniciar sesión para leer la gobernanza.",
        GovernanceSay::Forbidden => "Esta cuenta no puede leer la gobernanza de la instancia.",
        GovernanceSay::Policy => "Una política de la instancia rechazó la lectura.",
        GovernanceSay::NotServed => "Esta instancia no ofrece decisiones de gobernanza.",
        GovernanceSay::Limit => {
            "La instancia pidió a este dispositivo que espere antes de volver a leer."
        },
        GovernanceSay::TooOld => {
            "La instancia necesita una versión más reciente de esta aplicación."
        },
        GovernanceSay::Unreachable => "No se puede conectar con la instancia.",
        GovernanceSay::Unreadable => "No se pudo leer la respuesta de la instancia.",
        GovernanceSay::Status => "La instancia respondió {{status}}.",
        GovernanceSay::SettingsUnreadable => "no se pudo leer el archivo de ajustes {{file}}",
        GovernanceSay::SettingsInvalid => {
            "el archivo de ajustes {{file}} no contiene reglas de permisos válidas"
        },
        GovernanceSay::WithheldHere => "{{what}} aún no está disponible en este dispositivo.",
        GovernanceSay::CanDecisions => "Leer las decisiones de gobernanza",
        GovernanceSay::CanRules => "Abrir las reglas de permisos",
        GovernanceSay::CanAccess => "Pedir acceso",
    }
}
