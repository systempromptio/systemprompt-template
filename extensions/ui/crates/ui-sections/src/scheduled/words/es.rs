//! What the Scheduled section says in Spanish.

use super::ScheduledSay;

#[must_use]
pub(super) const fn text(key: ScheduledSay) -> &'static str {
    match key {
        ScheduledSay::NotChanged => "El cambio no se guardó",
        ScheduledSay::NotRun => "La tarea no se ha iniciado",
        ScheduledSay::CredentialNotChanged => "La credencial no se ha cambiado",
        ScheduledSay::Unreachable => {
            "Ninguna instancia con sesión iniciada llega a la nube. Vuelve a iniciar sesión e inténtalo de nuevo."
        },
        ScheduledSay::Detached => {
            "El almacén de tareas aún no está abierto. Espera un momento e inténtalo de nuevo."
        },
        ScheduledSay::Store => {
            "La tarea no se pudo guardar en este equipo. Comprueba el espacio libre en disco e inténtalo de nuevo."
        },
        ScheduledSay::Gone => "Esta tarea ya no está aquí. La lista se ha vuelto a leer.",
        ScheduledSay::Cloud => {
            "La nube no ha respondido a la solicitud. Inténtalo de nuevo en un momento."
        },
        ScheduledSay::LocalRun => {
            "Ejecutar una tarea en este equipo a petición aún no está disponible. Se ejecutará a su próxima hora programada."
        },
        ScheduledSay::GrantKind => {
            "Una credencial de servidor se concede desde el formulario de la tarea, donde se nombra su servidor."
        },
        ScheduledSay::Reserved => {
            "Ese nombre está reservado para el acceso a la nube. Elige otro nombre."
        },
        ScheduledSay::OtherKind => {
            "Ya existe una credencial con este nombre de otro tipo. Elige otro nombre."
        },
        ScheduledSay::Taken => {
            "Ya existe una credencial con este nombre. Sustitúyela o elige otro nombre."
        },
        ScheduledSay::Rejected => "La nube no ha aceptado este valor. Revísalo y guarda de nuevo.",
        ScheduledSay::Invalid => {
            "Algunos campos necesitan atención. Revisa el nombre y el valor y guarda de nuevo."
        },
        ScheduledSay::CronCount => {
            "La programación necesita cinco campos: minuto, hora, día, mes y día de la semana."
        },
        ScheduledSay::CronMinute => {
            "El campo de minutos de la programación no se puede leer. Usa de 0 a 59."
        },
        ScheduledSay::CronHour => {
            "El campo de horas de la programación no se puede leer. Usa de 0 a 23."
        },
        ScheduledSay::CronDay => {
            "El campo de día de la programación no se puede leer. Usa de 1 a 31."
        },
        ScheduledSay::CronMonth => {
            "El campo de mes de la programación no se puede leer. Usa de 1 a 12."
        },
        ScheduledSay::CronWeekday => {
            "El campo de día de la semana no se puede leer. Usa de 0 a 6, empezando por el domingo."
        },
        ScheduledSay::CronNever => {
            "Esta programación nunca llega. Elige un día que exista en el mes."
        },
        ScheduledSay::Zone => "La zona horaria no es conocida. Elige una de la lista.",
        ScheduledSay::Copy => "{{name}} (copia)",
        ScheduledSay::NotOpened => "No se pudo abrir la página",
        other => more(other),
    }
}

const fn more(key: ScheduledSay) -> &'static str {
    match key {
        ScheduledSay::WithheldHere => "{{what}} todavía no está disponible en este dispositivo.",
        ScheduledSay::CanEdit => "Editar una tarea",
        ScheduledSay::CanDelete => "Eliminar una tarea",
        ScheduledSay::CanDuplicate => "Duplicar una tarea",
        ScheduledSay::CanMove => "Mover una tarea a este dispositivo",
        ScheduledSay::CanCredentials => "Gestionar credenciales",
        ScheduledSay::CanRuns => "El historial de ejecuciones",
        ScheduledSay::CanZone => "Elegir una zona horaria",
        ScheduledSay::CanUnscheduled => "Una tarea sin programación periódica",
        ScheduledSay::CanModel => "Elegir un modelo",
        ScheduledSay::CanIo => "Las entradas y salidas",
        ScheduledSay::CanStartPaused => "Crear una tarea que empieza en pausa",
        ScheduledSay::CanChat => "Crear una tarea en un chat",
        ScheduledSay::InstanceSignIn => {
            "La instancia ya no acepta este inicio de sesión. Vuelve a iniciar sesión."
        },
        ScheduledSay::InstanceForbidden => "La instancia no te permite hacer esto.",
        ScheduledSay::InstancePolicy => {
            "Una política de la instancia lo ha rechazado. Consulta a tu administrador."
        },
        ScheduledSay::InstanceGone => {
            "La instancia ya no tiene esto. La lista se ha vuelto a leer."
        },
        ScheduledSay::InstanceLimit => "Un límite de la instancia lo ha rechazado.",
        ScheduledSay::InstanceTooOld => {
            "Esta aplicación es más antigua de lo que acepta la instancia. Actualízala."
        },
        ScheduledSay::InstanceNetwork => {
            "No se pudo conectar con la instancia. Comprueba la conexión e inténtalo de nuevo."
        },
        ScheduledSay::InstanceStatus => {
            "La instancia respondió con un error ({{status}}). Inténtalo de nuevo."
        },
        ScheduledSay::InstanceAnswer => {
            "La instancia respondió de una forma que esta aplicación no entiende. Inténtalo de nuevo."
        },
        _ => "",
    }
}
