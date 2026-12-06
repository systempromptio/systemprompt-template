//! The Scheduled host side's words in Spanish.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::ThisComputer => "Este ordenador",
        ScheduledHostWords::ShowRuns => "Ejecuciones",
        ScheduledHostWords::ShowPlans => "Planes",
        ScheduledHostWords::PagesGroup => "Otras páginas de tareas programadas",
        ScheduledHostWords::CloudUnavailable => {
            "Cloud no esta disponible para esta cuenta en este momento, asi que la tarea no se creo. Ofrece crearla en este ordenador, o pide al usuario que lo intente mas tarde."
        },
        ScheduledHostWords::NoEvents => {
            "Aqui no se puede seguir ningun evento: ningun servidor conectado ofrece un evento que una tarea pueda seguir. No propongas una tarea de evento; propon una programacion o una tarea unica."
        },
        ScheduledHostWords::NotConnected => {
            "Sin conexión con Cloud. Inicia sesión en una instancia y vuelve a intentarlo."
        },
    }
}
