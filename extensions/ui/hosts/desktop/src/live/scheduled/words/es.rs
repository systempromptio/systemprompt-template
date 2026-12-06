//! The Scheduled host side's words in Spanish.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::ThisComputer => "Este ordenador",
        ScheduledHostWords::ShowRuns => "Ejecuciones",
        ScheduledHostWords::ShowPlans => "Planes",
        ScheduledHostWords::PagesGroup => "Otras páginas de tareas programadas",
        ScheduledHostWords::NotConnected => {
            "Sin conexión con Cloud. Inicia sesión en una instancia y vuelve a intentarlo."
        },
    }
}
