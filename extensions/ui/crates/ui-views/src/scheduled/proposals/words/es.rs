//! A routine proposal card's words in Spanish.

use super::ProposalWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: ProposalWords) -> &'static str {
    match key {
        ProposalWords::CreateTitle => "El agente quiere crear una tarea",
        ProposalWords::CreateNote => "No se crea nada hasta que pulses Programar.",
        ProposalWords::UpdateTitle => "El agente quiere cambiar una tarea",
        ProposalWords::UpdateNote => "No cambia nada hasta que pulses Guardar.",
        ProposalWords::DeleteTitle => "El agente quiere eliminar una tarea",
        ProposalWords::DeleteNote => {
            "Su programación se detiene. Las ejecuciones que ya ocurrieron se quedan donde están."
        },
        ProposalWords::RunTitle => "¿Ejecutar ahora?",
        ProposalWords::RunNote => {
            "Esta tarea está en No preguntar: puede editar archivos y ejecutar comandos sin preguntarte. No se ejecuta nada hasta que pulses Ejecutar ahora."
        },
        ProposalWords::SettingsTitle => "El agente quiere cambiar un ajuste",
        ProposalWords::Schedule => "Programar",
        ProposalWords::Save => "Guardar",
        ProposalWords::Delete => "Eliminar",
        ProposalWords::RunNow => "Ejecutar ahora",
        ProposalWords::Edit => "Editar antes",
        ProposalWords::DoneEditing => "Dejar de editar",
        ProposalWords::RejectReason => "Rechazar con un motivo",
        ProposalWords::Reject => "Rechazar",
        ProposalWords::Cancel => "Cancelar",
        ProposalWords::Reason => "Por qué no",
        ProposalWords::ReasonHint => "Dile al agente qué cambiar",
        ProposalWords::Name => "Nombre",
        ProposalWords::Instructions => "Instrucciones",
        ProposalWords::NewInstructions => "Nuevas instrucciones",
        ProposalWords::Changes => "Qué cambia",
        ProposalWords::Fields => "La tarea",
        ProposalWords::ChangeLine => "{{field}}: de {{before}} a {{after}}",
        ProposalWords::FieldLine => "{{field}}: {{value}}",
        ProposalWords::None => "Ninguno",
        ProposalWords::On => "Activado",
        ProposalWords::Off => "Desactivado",
        ProposalWords::FieldRoutine => "Tarea",
        ProposalWords::FieldSchedule => "Programación",
        ProposalWords::FieldPlace => "Se ejecuta en",
        ProposalWords::FieldPermissions => "Permisos",
        ProposalWords::FieldFolder => "Carpeta del proyecto",
        ProposalWords::FieldConnectors => "Conectores",
        ProposalWords::FieldNotify => "Notificaciones",
        ProposalWords::FieldRuns => "Ejecuta",
        ProposalWords::FieldCheck => "Solo si",
        ProposalWords::FieldRetry => "Si falla",
        ProposalWords::FieldBackground => "Seguir ejecutando tareas con la aplicación cerrada",
        ProposalWords::FieldOrigin => "Origen",
        ProposalWords::WarnBypass => {
            "La tarea puede editar archivos y ejecutar comandos sin preguntarte."
        },
        ProposalWords::WarnCommand => {
            "Cada ejecución lanza este comando en tu ordenador como tú, sin preguntar."
        },
        ProposalWords::WarnAsks => {
            "Cada ejecución espera tu respuesta cuando necesita permiso para una herramienta."
        },
        ProposalWords::Missing => {
            "Aún no está en tus credenciales: {{names}}. Créalas allí primero; el agente nunca pide sus valores en el chat."
        },
        ProposalWords::Credentials => "Credenciales",
        ProposalWords::ShowInput => "Mostrar la entrada completa",
        ProposalWords::HideInput => "Ocultar la entrada completa",
        ProposalWords::Failed => "No se hizo: {{cause}}",
        ProposalWords::Accepted => "Aceptada",
        ProposalWords::Rejected => "Rechazada",
        ProposalWords::RejectedWhy => "Rechazada: {{reason}}",
        ProposalWords::CmdAccept => "Aceptar la propuesta",
        ProposalWords::CmdEdit => "Editar la propuesta antes",
        ProposalWords::CmdCancelEdit => "Dejar de editar la propuesta",
        ProposalWords::CmdOpenReject => "Rechazar la propuesta con un motivo",
        ProposalWords::CmdCancelReject => "Conservar la propuesta",
        ProposalWords::CmdReject => "Rechazar la propuesta",
        ProposalWords::CmdToggleInput => "Mostrar u ocultar la entrada completa",
        ProposalWords::CmdCredentials => "Abrir las credenciales",
        ProposalWords::CreateWithChat => "Crear con un chat",
        ProposalWords::CmdCreateWithChat => "Crear una tarea programada en un chat",
        ProposalWords::SetupPrompt => {
            "Ayúdame a configurar una tarea programada. Pregúntame qué debe hacer, con qué frecuencia y cuándo debe ejecutarse, y después créala."
        },
        ProposalWords::FieldEvent => "Sigue",
        ProposalWords::FieldCommand => "Comando",
        ProposalWords::WithheldLine => "{{field}}: {{value}}. Este equipo aún no lo ejecuta.",
        ProposalWords::CloudWaiting => {
            "Esperando el acceso a Cloud. Podrás responder esta tarjeta cuando Cloud esté listo."
        },
        ProposalWords::CloudUnavailable => {
            "Cloud no está disponible para esta cuenta, así que la tarea no se creó allí. Se ha avisado al agente."
        },
        ProposalWords::RetryValue => {
            "{{attempts}} intentos más, con {{minutes}} minutos entre ellos"
        },
    }
}
