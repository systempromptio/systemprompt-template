//! The Scheduled host side's words in Spanish.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::NotChanged => "La tarea programada no se ha cambiado",
        ScheduledHostWords::NotRun => "La tarea no se ha iniciado",
        ScheduledHostWords::CredentialNotChanged => "La credencial no se ha cambiado",
        ScheduledHostWords::Withheld => {
            "Ninguna instancia con sesión iniciada llega a la nube. Vuelve a iniciar sesión e inténtalo de nuevo."
        },
        ScheduledHostWords::Detached => {
            "El almacén de tareas aún no está abierto. Espera un momento e inténtalo de nuevo."
        },
        ScheduledHostWords::Store => {
            "La tarea no se pudo guardar en este equipo. Comprueba el espacio libre en disco e inténtalo de nuevo."
        },
        ScheduledHostWords::Gone => "Esta tarea ya no está aquí. La lista se ha vuelto a leer.",
        ScheduledHostWords::Cloud => {
            "La nube no ha respondido a la solicitud. Inténtalo de nuevo en un momento."
        },
        ScheduledHostWords::LocalRun => {
            "Ejecutar una tarea en este equipo a petición aún no está disponible. Se ejecutará a su próxima hora programada."
        },
        ScheduledHostWords::GrantKind => {
            "Una credencial de servidor se concede desde el formulario de la tarea, donde se nombra su servidor."
        },
        ScheduledHostWords::Reserved => {
            "Ese nombre está reservado para el acceso a la nube. Elige otro nombre."
        },
        ScheduledHostWords::OtherKind => {
            "Ya existe una credencial con este nombre de otro tipo. Elige otro nombre."
        },
        ScheduledHostWords::Taken => {
            "Ya existe una credencial con este nombre. Sustitúyela o elige otro nombre."
        },
        ScheduledHostWords::Rejected => {
            "La nube no ha aceptado este valor. Revísalo y guarda de nuevo."
        },
        ScheduledHostWords::Invalid => {
            "Algunos campos necesitan atención. Revisa el nombre y el valor y guarda de nuevo."
        },
        ScheduledHostWords::CronCount => {
            "La programación necesita cinco campos: minuto, hora, día, mes y día de la semana."
        },
        ScheduledHostWords::CronMinute => {
            "El campo de minutos de la programación no se puede leer. Usa de 0 a 59."
        },
        ScheduledHostWords::CronHour => {
            "El campo de horas de la programación no se puede leer. Usa de 0 a 23."
        },
        ScheduledHostWords::CronDay => {
            "El campo de día de la programación no se puede leer. Usa de 1 a 31."
        },
        ScheduledHostWords::CronMonth => {
            "El campo de mes de la programación no se puede leer. Usa de 1 a 12."
        },
        ScheduledHostWords::CronWeekday => {
            "El campo de día de la semana no se puede leer. Usa de 0 a 6, empezando por el domingo."
        },
        ScheduledHostWords::CronNever => {
            "Esta programación nunca llega. Elige un día que exista en el mes."
        },
        ScheduledHostWords::Zone => "La zona horaria no es conocida. Elige una de la lista.",
        ScheduledHostWords::ThisComputer => "Este equipo",
        ScheduledHostWords::Copy => "{{name}} (copia)",
        ScheduledHostWords::ShowRuns => "Ejecuciones",
        ScheduledHostWords::ShowPlans => "Planes",
        ScheduledHostWords::PagesGroup => "Otras páginas de tareas programadas",
        ScheduledHostWords::NotConnected => {
            "Sin conexión con Cloud. Inicia sesión en una instancia y vuelve a intentarlo."
        },
    }
}
