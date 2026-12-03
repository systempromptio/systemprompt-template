//! The phone's Scheduled words in Spanish.

use super::ScheduledPhoneWords;

#[must_use]
pub(super) const fn text(key: ScheduledPhoneWords) -> &'static str {
    match key {
        ScheduledPhoneWords::Schedules => "Programaciones",
        ScheduledPhoneWords::Schedule => "Programación",
        ScheduledPhoneWords::NewSchedule => "Nueva programación",
        ScheduledPhoneWords::EditSchedule => "Editar programación",
        ScheduledPhoneWords::Credentials => "Credenciales",
        ScheduledPhoneWords::You => "Tú",
        ScheduledPhoneWords::Started => "{{name}} ha iniciado una ejecución",
    }
}
