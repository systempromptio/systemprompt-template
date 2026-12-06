//! The Drive's words in Spanish.

use super::DrivePageWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: DrivePageWords) -> &'static str {
    match key {
        DrivePageWords::Drive => "Drive",
        DrivePageWords::Path => "Ruta de la carpeta",
        DrivePageWords::Tree => "Documentos y carpetas",
        DrivePageWords::Loading => "Cargando el Drive",
        DrivePageWords::Search => "Buscar documentos",
        DrivePageWords::SearchHint => "Buscar",
        DrivePageWords::SortBy => "Orden: {{order}}",
        DrivePageWords::SortUpdated => "Última modificación",
        DrivePageWords::SortName => "Nombre",
        DrivePageWords::SortSize => "Tamaño",
        DrivePageWords::Expand => "Mostrar el contenido",
        DrivePageWords::Collapse => "Ocultar el contenido",
        DrivePageWords::LoadMore => "Cargar más documentos",
        DrivePageWords::LoadingMore => "Quedan más documentos por cargar",
        DrivePageWords::Empty => "Aquí no hay documentos.",
        DrivePageWords::OfflineEmpty => "Todavía no hay nada guardado en este dispositivo.",
        DrivePageWords::NoMatches => "Ningún documento coincide.",
        DrivePageWords::OpenInBrowser => "Abrir en el navegador",
        DrivePageWords::SignInAsYourself => "Iniciar sesión con tu cuenta",
        DrivePageWords::ReviewWhere => {
            "Un cambio lo acepta una persona. Inicia sesión con tu cuenta y respóndelo aquí."
        },
        DrivePageWords::ReviewFrom => {
            "Iniciar sesión con tu cuenta para revisar el cambio de {{author}}"
        },
        DrivePageWords::Accept => "Aceptar",
        DrivePageWords::Reject => "Rechazar",
        DrivePageWords::AcceptFrom => "Aceptar el cambio de {{author}}",
        DrivePageWords::RejectFrom => "Rechazar el cambio de {{author}}",
        DrivePageWords::ProposalLanded => "Cambio propuesto aplicado",
        DrivePageWords::ProposalDeclined => "Cambio propuesto rechazado",
        DrivePageWords::Unavailable => "Drive no disponible",
        DrivePageWords::Retry => "Reintentar",
        DrivePageWords::NextLoad => "Comprueba la conexión y vuelve a intentarlo.",
        DrivePageWords::OfflineTitle => "Sin conexión",
        DrivePageWords::Offline => "Los documentos nuevos aparecen cuando vuelva la conexión",
        DrivePageWords::Saved => "Se muestra el Drive tal como se guardó {{when}}",
        DrivePageWords::DeniedTitle => "Drive bloqueado por una política",
        DrivePageWords::DeniedPolicy => {
            "La política de tu organización mantiene el Drive cerrado en este dispositivo"
        },
        DrivePageWords::DeniedRule => {
            "La regla {{rule}} mantiene el Drive cerrado en este dispositivo"
        },
        DrivePageWords::NextDenied => "Pide acceso al Drive a un administrador.",
        DrivePageWords::AskAccess => "Pedir acceso",
        DrivePageWords::HarnessWithheld => {
            "Esta instancia no da servicio a esta aplicación; un administrador puede activarlo."
        },
        DrivePageWords::ExtensionNotAdmitted => {
            "Esta instancia no tiene la extensión Drive; un administrador puede activarla."
        },
        DrivePageWords::Preview => "Vista previa del documento",
        DrivePageWords::ClosePreview => "Cerrar la vista previa",
        DrivePageWords::PreviewLoading => "Cargando el documento",
        DrivePageWords::NoBody => "Este documento no tiene texto que mostrar aquí.",
        DrivePageWords::Truncated => {
            "La vista previa termina aquí. Abre el documento en el navegador para leer el resto."
        },
        DrivePageWords::Details => "Detalles",
        DrivePageWords::Revisions => "Revisiones",
        DrivePageWords::NoRevisions => "Todavía no hay revisiones registradas.",
        DrivePageWords::Revision => "{{label}}, {{by}}, {{when}}",
        DrivePageWords::NextPreview => "Ábrelo en el navegador.",
        DrivePageWords::Sync => "Sincronización",
        DrivePageWords::Conflict => "Conflicto",
        DrivePageWords::NotSynced => "Sin sincronizar",
        DrivePageWords::Synced => "Todo está sincronizado",
        DrivePageWords::SyncPaused => "La sincronización espera a la conexión",
        DrivePageWords::Syncing => "Sincronizando",
        DrivePageWords::SyncingFigures => "Sincronizando {{items}}, {{moved}}",
        DrivePageWords::OfTotal => "{{done}} de {{total}}",
        DrivePageWords::ItemOne => "{{count}} elemento",
        DrivePageWords::ItemOther => "{{count}} elementos",
        DrivePageWords::RetrySync => "Sincronizar de nuevo",
        DrivePageWords::Resolve => "Resolver",
        DrivePageWords::ShowIssues => "Mostrar",
        DrivePageWords::HideIssues => "Ocultar",
        DrivePageWords::IssuesSummary => "{{parts}}. {{verb}}",
        DrivePageWords::ProblemOne => "{{count}} problema",
        DrivePageWords::ProblemOther => "{{count}} problemas",
        DrivePageWords::ConflictOne => "{{count}} documento cambiado en dos sitios",
        DrivePageWords::ConflictOther => "{{count}} documentos cambiados en dos sitios",
        DrivePageWords::FailureOne => "{{count}} documento no se sincronizó",
        DrivePageWords::FailureOther => "{{count}} documentos no se sincronizaron",
        DrivePageWords::NextConflict => "Elige qué copia conservar.",
        DrivePageWords::NextSync => {
            "La sincronización vuelve a intentarlo sola, o sincroniza ahora."
        },
        DrivePageWords::SyncFolder => "Carpeta de sincronización",
        DrivePageWords::SyncsTo => "Se sincroniza en {{path}}",
        DrivePageWords::NoFolder => "Elige una carpeta para guardar el Drive en este dispositivo.",
        DrivePageWords::ChooseFolder => "Elegir carpeta",
        DrivePageWords::ChangeFolder => "Cambiar carpeta",
        DrivePageWords::StopSync => "Dejar de sincronizar",
        DrivePageWords::NextFolder => "Vuelve a elegir la carpeta.",
        DrivePageWords::Comments => "Comentarios",
        DrivePageWords::CommentLabel => "{{author}}, {{ago}}: {{body}}",
        DrivePageWords::NoComments => "Este documento no tiene comentarios.",
        DrivePageWords::CommentsLoading => "Cargando los comentarios",
        DrivePageWords::Resolved => "Resuelto",
        DrivePageWords::ResolveThread => "Resolver",
        DrivePageWords::NextThread => "Vuelve a intentarlo en un momento.",
        DrivePageWords::Folded => "Carpetas intermedias: {{names}}",
        DrivePageWords::KindFolder => "Carpeta",
        DrivePageWords::KindMarkdown => "Documento Markdown",
        DrivePageWords::KindText => "Texto sin formato",
        DrivePageWords::KindCode => "Archivo de código",
        DrivePageWords::KindImage => "Imagen",
        DrivePageWords::KindOther => "Archivo",
        DrivePageWords::Modified => "Modificado {{when}}",
        DrivePageWords::SyncIn => "Sincronizado",
        DrivePageWords::SyncPending => "Esperando para sincronizar",
        DrivePageWords::SyncTwoPlaces => "Cambiado en dos sitios",
        DrivePageWords::SyncCloudOnly => "Solo en el Drive",
        DrivePageWords::AgoNow => "ahora mismo",
        DrivePageWords::AgoMinutes => "hace {{count}} min",
        DrivePageWords::AgoHours => "hace {{count}} h",
        DrivePageWords::AgoDays => "hace {{count}} d",
        DrivePageWords::Bytes => "{{size}} B",
        DrivePageWords::Kilobytes => "{{size}} KB",
        DrivePageWords::Megabytes => "{{size}} MB",
        DrivePageWords::Gigabytes => "{{size}} GB",
        DrivePageWords::Terabytes => "{{size}} TB",
        DrivePageWords::DecimalMark => ",",
        DrivePageWords::CmdOpenCrumb => "Ir a esta carpeta",
        DrivePageWords::CmdSort => "Cambiar el orden del Drive",
        DrivePageWords::CmdClearSearch => "Borrar la búsqueda del Drive",
        DrivePageWords::CmdReload => "Recargar el Drive",
        DrivePageWords::CmdSyncNow => "Sincronizar el Drive ahora",
        DrivePageWords::CmdShowIssues => "Mostrar los problemas de sincronización",
        DrivePageWords::CmdResolve => "Resolver este conflicto de sincronización",
        DrivePageWords::CmdReview => {
            "Iniciar sesión con tu cuenta para revisar los cambios propuestos"
        },
        DrivePageWords::CmdAccept => "Aceptar el cambio propuesto",
        DrivePageWords::CmdReject => "Rechazar el cambio propuesto",
        DrivePageWords::CmdAsk => "Pedir acceso al Drive",
        DrivePageWords::CmdChooseFolder => "Elegir la carpeta de sincronización del Drive",
        DrivePageWords::CmdStopSync => "Dejar de sincronizar el Drive",
        DrivePageWords::CmdReplyTo => "Responder a este hilo",
        DrivePageWords::CmdSendReply => "Enviar la respuesta",
        DrivePageWords::CmdDiscardReply => "Descartar la respuesta",
        DrivePageWords::CmdResolveThread => "Resolver este hilo",
        DrivePageWords::CmdOpenReference => "Abrir la conversación mencionada",
    }
}
