//! The schedule page's words in Spanish.

use super::ScheduleWords;

#[must_use]
pub(super) const fn text(key: ScheduleWords) -> &'static str {
    match key {
        ScheduleWords::Title => "Programación",
        ScheduleWords::PageLabel => "Programación {{name}}",
        ScheduleWords::Status => "Estado",
        ScheduleWords::Active => "Activa",
        ScheduleWords::Agent => "Agente",
        ScheduleWords::Cadence => "Frecuencia",
        ScheduleWords::NextRun => "Próxima ejecución",
        ScheduleWords::NoNextRun => "Ninguna ejecución prevista",
        ScheduleWords::LastRun => "Última ejecución",
        ScheduleWords::NeverRan => "Aún no se ha ejecutado",
        ScheduleWords::Pause => "Pausar",
        ScheduleWords::Resume => "Reanudar",
        ScheduleWords::RunNow => "Ejecutar ahora",
        ScheduleWords::Runs => "Ejecuciones",
        ScheduleWords::AllRuns => "Abrir todas las ejecuciones",
        ScheduleWords::ScheduleRuns => "Ejecuciones de esta programación",
        ScheduleWords::RunsNotOffered => {
            "Aún no disponible en el teléfono: su cliente no puede listar las ejecuciones de una programación. Abre todas las ejecuciones para encontrarlas."
        },
        ScheduleWords::Questions => "Preguntas y respuestas",
        ScheduleWords::QuestionsHint => {
            "Una ejecución que pregunta algo muestra la pregunta en su página, con un campo de respuesta debajo."
        },
        ScheduleWords::Answer => "Responder aquí",
        ScheduleWords::AnswerNotOffered => {
            "Aún no disponible en el teléfono: su cliente no tiene una llamada para responder aquí la pregunta de una ejecución programada."
        },
        ScheduleWords::Proposals => "Cambios propuestos",
        ScheduleWords::ProposalsHint => {
            "Un agente puede proponer crear, cambiar o quitar una programación; la propuesta espera tu respuesta."
        },
        ScheduleWords::Review => "Revisar una propuesta",
        ScheduleWords::ProposalNotOffered => {
            "Aún no disponible en el teléfono: su cliente no tiene una llamada para leer, aceptar o rechazar una propuesta."
        },
        ScheduleWords::Manage => "Gestionar",
        ScheduleWords::Edit => "Editar",
        ScheduleWords::Delete => "Eliminar",
        ScheduleWords::ManageNotOffered => {
            "Aún no disponible en el teléfono: su cliente no tiene una llamada para editar o eliminar una programación."
        },
        ScheduleWords::Gone => "Esta programación ya no aparece.",
        ScheduleWords::GoneNext => "Vuelve a las programaciones para ver las que hay.",
    }
}
