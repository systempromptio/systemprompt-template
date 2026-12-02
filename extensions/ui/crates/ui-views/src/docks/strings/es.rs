//! The docks' words in Spanish.

use super::DockWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: DockWords) -> &'static str {
    match key {
        DockWords::Dock => "Esperándote",
        DockWords::Question => "Pregunta del asistente",
        DockWords::Answer => "Responder",
        DockWords::NextQuestion => "Siguiente pregunta",
        DockWords::Skip => "Omitir",
        DockWords::Sending => "Enviando tu respuesta",
        DockWords::Skipping => "Omitiendo la pregunta",
        DockWords::OwnAnswer => "Tu propia respuesta",
        DockWords::OwnPlaceholder => "O escribe tu propia respuesta",
        DockWords::Options => "Opciones",
        DockWords::Offline => "Tu respuesta se guarda y se enviará cuando vuelva la conexión.",
        DockWords::RefusedTitle => "Respuesta no registrada",
        DockWords::NextAnswer => "Responde de nuevo u omite la pregunta.",
        DockWords::Show => "Mostrar",
        DockWords::BringForward => "Traer al frente una solicitud en espera",
        DockWords::Hide => "Bajar la solicitud en espera",
        DockWords::Unhide => "Mostrar la solicitud en espera",
        DockWords::Focus => "Ir a la solicitud en espera",
        DockWords::ApproveHead => "Aprobar la solicitud en espera",
        DockWords::DenyHead => "Denegar la solicitud en espera",
        DockWords::PermissionTitle => "Permiso necesario",
        DockWords::Deny => "Denegar",
        DockWords::DenyWithReason => "Denegar con motivo",
        DockWords::AllowOnce => "Permitir una vez",
        DockWords::AllowAlways => "Permitir siempre",
        DockWords::ConfirmAlways => "Confirmar",
        DockWords::Cancel => "Cancelar",
        DockWords::Back => "Atrás",
        DockWords::Reason => "Motivo de la denegación",
        DockWords::ReasonPlaceholder => "Dile al asistente qué hacer en su lugar",
        DockWords::Queued => {
            "En cola, sin enviar: se enviará cuando vuelva la conexión. Si la solicitud caduca antes, la llamada no se ejecuta."
        },
        DockWords::NextApproval => "Permítela o deniégala de nuevo.",
        DockWords::Previous => "Anterior",
        DockWords::Next => "Siguiente",
        DockWords::PreviousNamed => "Solicitud en espera anterior",
        DockWords::NextNamed => "Siguiente solicitud en espera",
        DockWords::Expand => "Mostrar más",
        DockWords::Collapse => "Mostrar menos",
        DockWords::ToggleExpand => "Mostrar más o menos de la solicitud en espera",
        DockWords::SignInTitle => "Sesión caducada",
        DockWords::SignIn => "Volver a iniciar sesión",
        DockWords::SignInBody => {
            "Tu sesión ha caducado. Vuelve a iniciar sesión para seguir trabajando."
        },
        DockWords::SignInBodyNamed => {
            "Tu sesión en {{name}} ha caducado. Vuelve a iniciar sesión para seguir trabajando."
        },
        DockWords::OfflineTitle => "Sin conexión",
        DockWords::OfflineSaved => "Tu trabajo está guardado en este dispositivo.",
        DockWords::OfflineUnsaved => "No se ha guardado nada desde que se perdió la conexión.",
        DockWords::QueuedOne => "{{count}} acción espera a enviarse cuando vuelva la conexión.",
        DockWords::QueuedOther => {
            "{{count}} acciones esperan a enviarse cuando vuelva la conexión."
        },
        DockWords::LoweredOffline => "Sin conexión. Puedes seguir escribiendo.",
        DockWords::LoweredQueued => "Sin conexión. {{count}} pendientes de enviar.",
        DockWords::KeepWriting => "Seguir escribiendo",
        DockWords::Retry => "Reintentar",
        DockWords::Retrying => "Reintentando",
        DockWords::RetryConnection => "Reintentar la conexión",
        DockWords::RetrySend => "Reintentar el envío fallido",
        DockWords::SendFailedTitle => "Mensaje sin enviar",
        DockWords::NextSend => "Reinténtalo, o edita el borrador y vuelve a enviarlo.",
        DockWords::EditDraft => "Editar borrador",
        DockWords::Discard => "Descartar",
        DockWords::DiscardDraft => "Descartar el borrador que no se envió",
        DockWords::ReviewTitle => "Sesión revertida",
        DockWords::Reverted => {
            "Se volvió a un mensaje anterior. Enviar un mensaje lo hace definitivo."
        },
        DockWords::Restore => "Restaurar",
        DockWords::Restoring => "Restaurando la sesión",
        DockWords::NextRestore => {
            "Vuelve a restaurar, o sigue escribiendo para que la reversión sea definitiva."
        },
        DockWords::SignInPalette => "Volver a iniciar sesión en la instancia",
        DockWords::EditDraftPalette => "Editar el borrador que no se envió",
        DockWords::RestorePalette => "Restaurar la sesión revertida",
        DockWords::SkipPalette => "Omitir la pregunta en espera",
        DockWords::WidenPalette => "Permitir siempre la solicitud en espera",
        DockWords::ReasonPalette => "Denegar la solicitud en espera con un motivo",
        DockWords::AllowNamed => "Permitir una vez: {{title}}",
        DockWords::DenyNamed => "Denegar: {{title}}",
        DockWords::AlwaysNamed => "Permitir siempre en {{root}}",
        DockWords::Widens => {
            "¿Permitir a partir de ahora toda solicitud de {{permission}} bajo esta regla, sin preguntar?"
        },
        DockWords::Rule => "Tu regla de {{permission}}",
        DockWords::QuestionOf => "Pregunta {{at}} de {{total}}",
        DockWords::Place => "{{at}} de {{total}}",
        DockWords::AnnounceApproval => "Aprobación necesaria: {{title}}",
        DockWords::AnnounceQuestion => "El asistente pregunta: {{question}}",
        DockWords::AnnounceNotice => "Aviso: {{title}}",
        DockWords::AnnouncePlace => "{{words}}, {{place}} en espera",
    }
}
