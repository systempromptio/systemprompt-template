//! The Library's words in Spanish.

use super::LibraryWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: LibraryWords) -> &'static str {
    match key {
        LibraryWords::Title => "Drive",
        LibraryWords::ScopeLabel => "Mostrar",
        LibraryWords::Recent => "Recientes",
        LibraryWords::Mine => "Míos",
        LibraryWords::Shared => "Compartidos conmigo",
        LibraryWords::Chats => "De este chat",
        LibraryWords::Search => "Buscar por nombre",
        LibraryWords::Upload => "Subir",
        LibraryWords::Uploading => "Subiendo «{{name}}»…",
        LibraryWords::Refresh => "Actualizar",
        LibraryWords::Loading => "Cargando el Drive",
        LibraryWords::Empty => "No hay documentos aquí.",
        LibraryWords::NoMatches => "Ningún nombre de documento coincide con «{{query}}».",
        LibraryWords::ListFailed => "No se ha podido leer el Drive.",
        LibraryWords::Retry => "Reintentar",
        LibraryWords::More => "Cargar más documentos",
        LibraryWords::FolderKind => "Carpeta",
        LibraryWords::Updated => "Actualizado el {{date}}",
        LibraryWords::FolderUp => "Volver a {{folder}}",
        LibraryWords::PaneLabel => "Vista del documento",
        LibraryWords::PaneRead => "Documento",
        LibraryWords::PaneComments => "Comentarios",
        LibraryWords::PaneShare => "Compartir",
        LibraryWords::Opening => "Abriendo el documento",
        LibraryWords::Unreadable => "Este documento no se puede mostrar en el teléfono.",
        LibraryWords::BodyFailed => "No se ha podido abrir el documento.",
        LibraryWords::Previous => "Página anterior",
        LibraryWords::Next => "Página siguiente",
        LibraryWords::PageOf => "{{page}} / {{count}}",
        LibraryWords::PageLoading => "Dibujando la página {{page}}",
        LibraryWords::CommentsLoading => "Leyendo los comentarios",
        LibraryWords::NoComments => "Todavía no hay comentarios.",
        LibraryWords::CommentsFailed => "No se han podido leer los comentarios.",
        LibraryWords::Resolved => "Resuelto",
        LibraryWords::Reply => "Responder",
        LibraryWords::ReplyTo => "Respondiendo a {{author}}",
        LibraryWords::CancelReply => "Cancelar",
        LibraryWords::CommentField => "Añadir un comentario",
        LibraryWords::Send => "Enviar",
        LibraryWords::ReadOnly => {
            "Puedes leer este documento y sus comentarios, pero no escribirlos."
        },
        LibraryWords::PdfNoComments => "Un PDF no admite comentarios.",
        LibraryWords::Someone => "Alguien",
        LibraryWords::Wrote => "{{author}} escribió: {{body}}",
        LibraryWords::ShareHint => "Quién puede ver este documento",
        LibraryWords::ShareLoading => "Leyendo quién tiene acceso",
        LibraryWords::ShareFailed => "No se ha podido leer quién tiene acceso.",
        LibraryWords::Owner => "Propietario",
        LibraryWords::YourAccess => "Tu acceso",
        LibraryWords::Inherited => "Desde {{folder}}",
        LibraryWords::LevelOwn => "Propietario",
        LibraryWords::LevelEdit => "Editar",
        LibraryWords::LevelComment => "Comentar",
        LibraryWords::LevelView => "Ver",
        LibraryWords::LevelShare => "Compartir",
        LibraryWords::CopyLink => "Copiar enlace interno",
        LibraryWords::LinkCopied => "Enlace interno copiado",
        LibraryWords::LinkCopiedHint => "Solo lo abre quien tenga acceso",
        LibraryWords::PictureOf => "Imagen de {{name}}",
        LibraryWords::NotOffered => "Aún no está en el teléfono",
    }
}
