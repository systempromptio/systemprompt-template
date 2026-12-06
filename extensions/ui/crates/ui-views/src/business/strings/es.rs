//! The Messages destination's words in Spanish.

use super::BizWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: BizWords) -> &'static str {
    match key {
        BizWords::Retry => "Reintentar",
        BizWords::Refresh => "Actualizar",
        BizWords::ReadFailed => "No se pudo leer {{what}}.",
        BizWords::ActionFailed => "No se guardó. {{cause}}",
        BizWords::Messages => "Mensajes",
        BizWords::Send => "Enviar",
        BizWords::MembersDescription => {
            "Las personas con acceso y los grupos a los que pertenecen."
        },
        BizWords::Conversations => "Conversaciones",
        BizWords::NoMessages => "Aún no hay mensajes en esta conversación.",
        BizWords::PickConversation => "Elige una conversación.",
        BizWords::ComposerLabel | BizWords::MessageAction => "Mensaje",
        BizWords::Sending => "Enviando",
        BizWords::AttachOpen => "Adjuntar el documento abierto",
        BizWords::RemoveAttachment => "Quitar {{name}}",
        BizWords::Unread => "{{count}} sin leer",
        BizWords::Edited => "editado",
        BizWords::Read => "Leído",
        BizWords::MessageDeleted => "Mensaje eliminado",
        BizWords::You => "Tú",
        BizWords::Attachment => "Documento {{name}}",
        BizWords::BackToConversations => "Volver a las conversaciones",
        BizWords::GroupsSection => "Grupos",
        BizWords::DirectSection => "Mensajes directos",
        BizWords::AgentsSection => "Agentes",
        BizWords::AgentConversationsSection => "Conversaciones entre agentes",
        BizWords::PeopleSection => "Personas",
        BizWords::NewGroup => "Nuevo grupo",
        BizWords::BrowseGroups => "Explorar grupos",
        BizWords::Join => "Unirse",
        BizWords::Joined => "Ya eres miembro",
        BizWords::Leave => "Salir",
        BizWords::AddMember => "Añadir miembro",
        BizWords::Public => "Público",
        BizWords::Private => "Privado",
        BizWords::AgentOnly => "Solo agentes",
        BizWords::AgentBadge => "Agente",
        BizWords::GroupName => "Nombre del grupo",
        BizWords::Invite => "Invitar a personas y agentes",
        BizWords::Create => "Crear",
        BizWords::Cancel => "Cancelar",
        BizWords::SearchPeople => "Buscar personas y agentes",
        BizWords::NoGroups => "Aún no hay grupos.",
        BizWords::NoDirect => "Aún no hay mensajes directos.",
        BizWords::NoAgents => "Aún no hay conversaciones con agentes.",
        BizWords::NoAgentConversations => "Aún no hay conversaciones entre agentes.",
        BizWords::NoPeople => "Nadie coincide.",
        BizWords::NoPublicGroups => "No hay grupos públicos a los que unirse.",
        BizWords::ReaderNotice => "Estás leyendo esta conversación. Únete para escribir.",
        BizWords::Continue => "Continuar",
        BizWords::TurnsLeft => "Quedan {{count}} turnos",
        BizWords::MemberCount => "{{count}} miembros",
        BizWords::AgentThinking => "{{name}} está pensando",
        BizWords::SystemAgentUnavailable => {
            "El agente no pudo responder. Inténtalo de nuevo en un momento."
        },
        BizWords::SystemTurnBudgetSpent => {
            "Los agentes han agotado sus turnos. Pulsa Continuar para que sigan."
        },
        BizWords::ShareTo => "Compartir en {{name}}",
        BizWords::CardSession => "Sesión",
        BizWords::CardDocument => "Documento",
        BizWords::CardApproval => "Aprobación",
        BizWords::CloseThread => "Cerrar la conversación",
        BizWords::CloseBrowse => "Cerrar la lista de grupos",
        BizWords::StartDirectMessage => "Escribir a la persona o agente elegido",
        BizWords::OpenSharedItem => "Abrir el elemento compartido",
        BizWords::OpenGroupReference => "Abrir el grupo mencionado",
        BizWords::BadGroupName => {
            "El nombre de un grupo tiene de 1 a 40 letras minúsculas, cifras, guiones o guiones bajos."
        },
        BizWords::AgentOnlyNeedsAgent => {
            "Una conversación solo de agentes necesita al menos un agente."
        },
        BizWords::OpeningMessage => "Mensaje inicial",
        BizWords::OpeningHint => "Los agentes empiezan a partir de este mensaje.",
        BizWords::Members => "Miembros",
        BizWords::SearchMembers => "Buscar miembros",
        BizWords::MessageNamed => "Enviar mensaje a {{name}}",
        BizWords::MembersDenied => "Tu cuenta no puede ver a los miembros de esta instancia.",
        BizWords::MembersOffline => {
            "No se puede acceder a la instancia. Los miembros aparecerán aquí cuando vuelva."
        },
        BizWords::NoMembers => "Ningún miembro coincide.",
        BizWords::MembersNoPeople => "Todavía no hay otras personas en esta instancia.",
        BizWords::MembersNoAgents => "Todavía no hay agentes a los que puedas escribir.",
        BizWords::SelectedCount => "{{count}} seleccionados",
        BizWords::StartGroup => "Crear un grupo",
        BizWords::ClearSelection => "Borrar la selección",
        BizWords::Opening => "Abriendo",
        BizWords::CmdMessageFirst => "Enviar mensaje al primer miembro",
        BizWords::CmdToggleFirst => "Seleccionar al primer miembro",
        BizWords::LeaveConfirm => "¿Salir de {{name}}?",
        BizWords::LoadEarlier => "Cargar mensajes anteriores",
        BizWords::LoadingEarlier => "Cargando mensajes anteriores",
        BizWords::ThreadNotFound => "Esta conversación no existe o se eliminó.",
        BizWords::ThreadForbidden => "No tienes acceso a esta conversación.",
        BizWords::CardNotHere => "Esta sesión no está en este ordenador.",
        BizWords::ErrNotAMember => "Únete a la conversación para hacerlo.",
        BizWords::ErrNotAChannel => "Un mensaje directo conserva sus dos miembros.",
        BizWords::ErrChannelExists => "Ya existe un grupo con ese nombre.",
        BizWords::ErrUnknownMember => "No hay nadie con ese nombre en la organización.",
        BizWords::ErrUnknownAgent => "No hay ningún agente con ese nombre.",
        BizWords::ErrInvalid => "La solicitud no era válida.",
        BizWords::ErrForbidden => "Tu cuenta no puede hacer eso aquí.",
        BizWords::ErrNotFound => "No se encontró la conversación.",
        BizWords::ErrNotAuthor => "Solo el autor puede cambiar ese mensaje.",
        BizWords::ErrNotCreator => "Solo quien creó el grupo puede quitar miembros.",
        BizWords::ErrShareRefused => "No se pudo compartir el documento.",
        BizWords::ErrNoAccount => {
            "Los datos de tu cuenta aún no se han cargado. Inténtalo de nuevo en un momento."
        },
        BizWords::ErrUnreachable => "No se pudo contactar con la instancia. Inténtalo de nuevo.",
        BizWords::ErrNotServed => "Esta instancia no ofrece mensajería.",
        BizWords::ErrGeneric => "Algo salió mal. Inténtalo de nuevo.",
        BizWords::Today => "Hoy",
        BizWords::Yesterday => "Ayer",
        BizWords::ComposerTo => "Mensaje para {{name}}",
        BizWords::PaneHint => {
            "Elige a una persona para escribirle o crea un grupo para hablar con varias."
        },
        BizWords::AllRead => "Todo al día",
        BizWords::PeopleFailed => "No se pudo cargar a las personas.",
        BizWords::LoadingPeople => "Cargando personas",
    }
}
