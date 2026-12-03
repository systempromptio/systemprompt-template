//! The Messages destination's words in Spanish.

use super::BizWords;

#[must_use]
pub(super) const fn text(key: BizWords) -> &'static str {
    match key {
        BizWords::Retry => "Reintentar",
        BizWords::Refresh => "Actualizar",
        BizWords::Loading => "Cargando",
        BizWords::ReadFailed => "No se pudo leer {{what}}.",
        BizWords::ActionFailed => "No se guardó. {{cause}}",
        BizWords::Messages => "Mensajes",
        BizWords::Send => "Enviar",
        BizWords::Conversations => "Conversaciones",
        BizWords::NoConversations => "Aún no hay conversaciones.",
        BizWords::NoMessages => "Aún no hay mensajes en esta conversación.",
        BizWords::ComposerLabel => "Mensaje",
        BizWords::Sending => "Enviando",
        BizWords::AttachOpen => "Adjuntar el documento abierto",
        BizWords::RemoveAttachment => "Quitar {{name}}",
        BizWords::Unread => "{{count}} sin leer",
        BizWords::Edited => "editado",
        BizWords::MessageDeleted => "Mensaje eliminado",
        BizWords::You => "Tú",
        BizWords::Attachment => "Documento {{name}}",
        BizWords::BackToConversations => "Volver a las conversaciones",
        BizWords::CmdOpen => "Abrir la primera conversación",
        BizWords::CmdRemoveAttachment => "Quitar el primer adjunto",
        BizWords::AgentBadge => "Agente",
        BizWords::ModeH2h => "Persona a persona",
        BizWords::ModeA2h => "Agente y persona",
        BizWords::ModeA2a => "Agente a agente",
        BizWords::WrittenBy => "Escrito por {{agent}} para {{person}}",
        BizWords::MachineNote => {
            "Los dos lados de esta conversación son agentes. Puedes leerla e intervenir con el cuadro de mensaje."
        },
        BizWords::MachineEarlier => "Mostrar {{count}} líneas anteriores",
        BizWords::MachineFewer => "Mostrar menos líneas",
        BizWords::CmdToggleEarlier => "Mostrar u ocultar las líneas anteriores de los agentes",
        BizWords::Members => "Miembros",
        BizWords::Search => "Buscar",
        BizWords::SearchMembers => "Buscar miembros",
        BizWords::MemberPerson => "Persona",
        BizWords::MemberGuest => "Invitado",
        BizWords::MessageAction => "Mensaje",
        BizWords::MessageNamed => "Enviar mensaje a {{name}}",
        BizWords::MembersDenied => "Tu cuenta no puede ver a los miembros de esta instancia.",
        BizWords::MembersOffline => {
            "No se puede acceder a la instancia. Los miembros aparecerán aquí cuando vuelva."
        },
        BizWords::NoMembers => "Ningún miembro coincide.",
        BizWords::SelectedCount => "{{count}} seleccionados",
        BizWords::StartGroup => "Crear un grupo",
        BizWords::GroupNeedsMore => "Elige al menos dos miembros para un grupo.",
        BizWords::ClearSelection => "Borrar la selección",
        BizWords::LoadMore => "Cargar más",
        BizWords::Opening => "Abriendo",
        BizWords::GroupName => "Nombre del grupo",
        BizWords::BadGroupName => {
            "El nombre de un grupo tiene de 1 a 40 letras minúsculas, cifras, guiones o guiones bajos."
        },
        BizWords::CmdMessageFirst => "Enviar mensaje al primer miembro",
        BizWords::CmdToggleFirst => "Seleccionar al primer miembro",
    }
}
