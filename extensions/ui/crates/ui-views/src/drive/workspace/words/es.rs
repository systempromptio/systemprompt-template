//! The open document's words in Spanish.

use super::WorkspaceWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: WorkspaceWords) -> &'static str {
    match key {
        WorkspaceWords::Workspace => "Documento abierto",
        WorkspaceWords::Bar => "Herramientas del documento",
        WorkspaceWords::Outline => "Contenido",
        WorkspaceWords::ShowOutline => "Mostrar el contenido",
        WorkspaceWords::HideOutline => "Ocultar el contenido",
        WorkspaceWords::ShowMarks => "Mostrar los comentarios en el documento",
        WorkspaceWords::Present => "Presentar",
        WorkspaceWords::ExitPresent => "Salir de la presentación",
        WorkspaceWords::Share => "Compartir",
        WorkspaceWords::ShareLevel => {
            "Tu acceso no te permite compartir este documento: su propietario sí puede."
        },
        WorkspaceWords::Download => "Descargar",
        WorkspaceWords::Mode => "Modo",
        WorkspaceWords::ModeRead => "Leer",
        WorkspaceWords::ModeEdit => "Editar",
        WorkspaceWords::EditLater => {
            "La edición llegará en una versión posterior. Lee y comenta aquí, o abre el documento en el navegador."
        },
        WorkspaceWords::EditLevel => {
            "Tu acceso te permite leer este documento: su propietario puede dejarte editarlo."
        },
        WorkspaceWords::CmdEdit => "Editar el documento",
        WorkspaceWords::CmdRead => "Leer el documento",
        WorkspaceWords::HereNow => "Aquí ahora: {{names}}",
        WorkspaceWords::MoreHere => "+{{count}}",
        WorkspaceWords::Loading => "Cargando el documento",
        WorkspaceWords::NextOpen => "Ábrelo en el navegador.",
        WorkspaceWords::ImageLoading => "Dibujando la imagen",
        WorkspaceWords::PdfPrevious => "Página anterior",
        WorkspaceWords::PdfNext => "Página siguiente",
        WorkspaceWords::PdfPage => "{{page}} / {{count}}",
        WorkspaceWords::PdfPageLoading => "Dibujando la página",
        WorkspaceWords::Unknown => {
            "Este tipo de archivo no se muestra aquí. Descárgalo para abrirlo."
        },
        WorkspaceWords::Unviewable => {
            "Este dispositivo no puede mostrar este archivo aquí. Descárgalo para abrirlo."
        },
        WorkspaceWords::Empty => "Este documento está vacío.",
        WorkspaceWords::MarksHere => "Comentarios aquí: {{count}}",
        WorkspaceWords::Details => "Detalles",
        WorkspaceWords::History => "Historial",
        WorkspaceWords::NoHistory => "Aún no hay revisiones registradas.",
        WorkspaceWords::Comments => "Comentarios",
        WorkspaceWords::CommentsLoading => "Cargando los comentarios",
        WorkspaceWords::NextComments => "Vuelve a abrir la pestaña para reintentar.",
        WorkspaceWords::Filter => "Qué comentarios",
        WorkspaceWords::FilterOpen => "Abiertos ({{count}})",
        WorkspaceWords::FilterResolved => "Resueltos ({{count}})",
        WorkspaceWords::NoOpen => {
            "No hay comentarios abiertos. Selecciona texto en el documento o pulsa Nuevo comentario."
        },
        WorkspaceWords::NoResolved => "No hay comentarios resueltos.",
        WorkspaceWords::NewComment => "Nuevo comentario",
        WorkspaceWords::SendComment => "Enviar",
        WorkspaceWords::OutlineCurrent => "{{heading}} (está aquí)",
        WorkspaceWords::ReadOnly => "Puedes leer este documento y sus comentarios, no escribirlos.",
        WorkspaceWords::PdfNoComments => "Un PDF no admite comentarios.",
        WorkspaceWords::AnchorOn => "Sobre «{{quote}}»",
        WorkspaceWords::CommentGone => "Este comentario ya no está en el documento.",
        WorkspaceWords::Reply => "Responder",
        WorkspaceWords::ReplyField => "Responde o menciona a @Agent",
        WorkspaceWords::SendReply => "Enviar",
        WorkspaceWords::CancelReply => "Cancelar",
        WorkspaceWords::Resolve => "Resolver",
        WorkspaceWords::Reopen => "Reabrir",
        WorkspaceWords::Resolved => "Resuelto",
        WorkspaceWords::NextThread => "Inténtalo de nuevo o abre el documento en el navegador.",
        WorkspaceWords::CmdBack => "Volver al Drive",
        WorkspaceWords::CmdOutline => "Mostrar u ocultar el contenido",
        WorkspaceWords::CmdMarks => "Mostrar u ocultar los comentarios en el documento",
        WorkspaceWords::CmdDrawer => "Mostrar u ocultar el panel lateral",
        WorkspaceWords::CmdHeading => "Ir a este encabezado",
        WorkspaceWords::CmdPresent => "Presentar el documento a pantalla completa",
        WorkspaceWords::CmdExitPresent => "Salir de la presentación",
        WorkspaceWords::CmdShare => "Compartir este documento",
        WorkspaceWords::CmdDownload => "Descargar este documento",
        WorkspaceWords::CmdNameMenu => "Mostrar u ocultar el menú del nombre del documento",
        WorkspaceWords::CmdOpenInfo => "Mostrar los detalles de este documento",
        WorkspaceWords::CmdOpenComments => "Mostrar los comentarios de este documento",
        WorkspaceWords::CmdOpenVersions => "Mostrar el historial de este documento",
        WorkspaceWords::CmdOpenProposals => "Mostrar los cambios pendientes de este documento",
        WorkspaceWords::CmdOpenChats => "Mostrar los chats vinculados a este documento",
        WorkspaceWords::CmdPrevious => "Ir a la página anterior",
        WorkspaceWords::CmdNext => "Ir a la página siguiente",
        WorkspaceWords::CmdNewComment => "Comentar el documento",
        WorkspaceWords::CmdSendComment => "Enviar el comentario",
        WorkspaceWords::CmdOpenThread => "Mostrar este comentario",
        WorkspaceWords::CmdReplyTo => "Responder a este comentario",
        WorkspaceWords::CmdSendReply => "Enviar la respuesta",
        WorkspaceWords::CmdCancelReply => "Descartar la respuesta",
        WorkspaceWords::CmdResolve => "Resolver este comentario",
        WorkspaceWords::CmdRestore => "Restaurar esta versión",
        WorkspaceWords::CmdReopen => "Reabrir este comentario",
        WorkspaceWords::CmdShowOpen => "Mostrar los comentarios abiertos",
        WorkspaceWords::CmdShowResolved => "Mostrar los comentarios resueltos",
        WorkspaceWords::PaneMore => "Más acciones",
        WorkspaceWords::PaneInfo => "Detalles, comentarios e historial",
        WorkspaceWords::OpenInDrive => "Abrir en Drive",
        WorkspaceWords::CmdOpenInDrive => "Abrir el documento en la página de Drive",
        WorkspaceWords::CmdMore => "Mostrar más acciones del documento",
        WorkspaceWords::CmdCloseMore => "Cerrar las demás acciones del documento",
        WorkspaceWords::Saved => "Guardado",
        WorkspaceWords::Saving => "Guardando",
        WorkspaceWords::Unsaved => "Aún sin guardar",
        WorkspaceWords::Offline => "Sin conexión: {{count}} en espera",
        WorkspaceWords::AccessChanged => "Tu acceso cambió",
        WorkspaceWords::Proposals => "Propuestas",
        WorkspaceWords::NoProposals => "No hay cambios pendientes en este documento.",
        WorkspaceWords::Panels => "Paneles del documento",
        WorkspaceWords::Sharing => "Compartir",
        WorkspaceWords::NoSharing => "Este documento no tiene el uso compartido abierto.",
        WorkspaceWords::Rename => "Cambiar nombre",
        WorkspaceWords::Move => "Mover",
        WorkspaceWords::Restore => "Restaurar",
        WorkspaceWords::RestoreRevision => "Restaurar la revisión {{label}}",
        WorkspaceWords::CmdRename => "Cambiar el nombre de este documento",
        WorkspaceWords::CmdMove => "Mover este documento a otra carpeta",
    }
}
