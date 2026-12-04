//! The Drive section's pages in Spanish.

use super::DriveWords;

#[must_use]
pub(super) const fn text(key: DriveWords) -> &'static str {
    if let Some(word) = head(key) {
        return word;
    }
    if let Some(word) = middle(key) {
        return word;
    }
    tail(key)
}

const fn head(key: DriveWords) -> Option<&'static str> {
    match key {
        DriveWords::Title | DriveWords::Top => Some("Drive"),
        DriveWords::Scopes => Some("Qué documentos"),
        DriveWords::Recent => Some("Recientes"),
        DriveWords::Mine => Some("Mis archivos"),
        DriveWords::Shared => Some("Compartidos"),
        DriveWords::Search => Some("Buscar por nombre"),
        DriveWords::ClearSearch => Some("Borrar la búsqueda"),
        DriveWords::BackTo => Some("Volver a {{folder}}"),
        DriveWords::Path => Some("Ruta"),
        DriveWords::SortName | DriveWords::NameLabel => Some("Nombre"),
        DriveWords::SortModified => Some("Última modificación"),
        DriveWords::SortKind => Some("Tipo"),
        DriveWords::SortBy => Some("Orden: {{key}}"),
        DriveWords::SortTitle => Some("Ordenar por"),
        DriveWords::New => Some("Nuevo"),
        DriveWords::NewTitle => Some("Añadir a esta carpeta"),
        DriveWords::NewFolder => Some("Carpeta nueva"),
        DriveWords::NewDocument => Some("Documento nuevo"),
        DriveWords::NewSheet => Some("Hoja de cálculo nueva"),
        DriveWords::NewDeck => Some("Presentación nueva"),
        DriveWords::Upload => Some("Subir un archivo"),
        DriveWords::Uploading => Some("Subiendo {{name}}…"),
        DriveWords::UploadFailed => Some("{{name}} no se subió"),
        DriveWords::Loading => Some("Cargando documentos"),
        DriveWords::EmptyFolder => {
            Some("Esta carpeta está vacía. Añade una carpeta, un documento o un archivo con Nuevo.")
        },
        DriveWords::EmptyRecent => {
            Some("Nada abierto últimamente. Los documentos que abras o cambies aparecen aquí.")
        },
        DriveWords::EmptyShared => Some("Aún no se ha compartido nada contigo."),
        DriveWords::NoMatches => Some("Ningún nombre coincide con «{{query}}»."),
        DriveWords::ListFailed => Some("No se pudieron leer los documentos"),
        DriveWords::Offline => Some("Estás sin conexión"),
        DriveWords::Retry => Some("Reintentar"),
        DriveWords::More => Some("Mostrar más"),
        DriveWords::Folder => Some("Carpeta"),
        DriveWords::KindMarkdown => Some("Markdown"),
        DriveWords::KindText => Some("Texto"),
        DriveWords::KindWord => Some("Documento"),
        DriveWords::KindSlides => Some("Presentación"),
        DriveWords::KindSheet => Some("Hoja de cálculo"),
        DriveWords::KindPdf => Some("PDF"),
        DriveWords::KindImage => Some("Imagen"),
        DriveWords::KindOther => Some("Archivo"),
        _ => None,
    }
}

const fn middle(key: DriveWords) -> Option<&'static str> {
    match key {
        DriveWords::OwnedBy => Some("De {{owner}}"),
        DriveWords::Actions => Some("Acciones para {{name}}"),
        DriveWords::Open => Some("Abrir"),
        DriveWords::Rename | DriveWords::RenameTitle => Some("Cambiar nombre"),
        DriveWords::Move => Some("Mover"),
        DriveWords::Copy => Some("Hacer una copia"),
        DriveWords::Share => Some("Compartir"),
        DriveWords::Select => Some("Seleccionar"),
        DriveWords::Trash => Some("Mover a la papelera"),
        DriveWords::SelectedCount => Some("{{count}} seleccionados"),
        DriveWords::SelectAll => Some("Seleccionar todo"),
        DriveWords::Done => Some("Listo"),
        DriveWords::Picked => Some("Seleccionado"),
        DriveWords::Save => Some("Guardar"),
        DriveWords::Create => Some("Crear"),
        DriveWords::Cancel => Some("Cancelar"),
        DriveWords::MoveTitle => Some("Mover a"),
        DriveWords::CopyTitle => Some("Copiar a"),
        DriveWords::MoveHere => Some("Mover aquí"),
        DriveWords::CopyHere => Some("Copiar aquí"),
        DriveWords::NoFolders => Some("No hay carpetas aquí."),
        DriveWords::TrashTitle => Some("¿Mover a la papelera?"),
        DriveWords::TrashOne => {
            Some("«{{name}}» saldrá de Drive. Puedes devolverlo justo después.")
        },
        DriveWords::TrashFolder => {
            Some("La carpeta «{{name}}» se eliminará. No se puede deshacer.")
        },
        DriveWords::TrashMany => Some(
            "{{count}} elementos saldrán de Drive. Las carpetas entre ellos se eliminan para siempre.",
        ),
        DriveWords::Trashed => Some("«{{name}}» se movió a la papelera."),
        DriveWords::Undo => Some("Deshacer"),
        DriveWords::Dismiss => Some("Descartar"),
        DriveWords::Comments => Some("Comentarios"),
        DriveWords::CommentsCount => Some("Comentarios ({{count}})"),
        DriveWords::NoComments => Some("Aún no hay comentarios. Escribe el primero abajo."),
        DriveWords::AddComment => Some("Añadir un comentario"),
        DriveWords::Post => Some("Publicar"),
        DriveWords::Resolve => Some("Resolver"),
        DriveWords::Reopen => Some("Reabrir"),
        DriveWords::Resolved => Some("Resuelto"),
        DriveWords::Revisions => Some("Revisiones"),
        DriveWords::NoRevisions => Some("Aún no hay revisiones."),
        DriveWords::ByAgent => Some("{{name}} (agente)"),
        _ => None,
    }
}

const fn tail(key: DriveWords) -> &'static str {
    match key {
        DriveWords::Restore => "Restaurar",
        DriveWords::RestoreTitle => "¿Restaurar esta revisión?",
        DriveWords::RestoreBody => {
            "El documento vuelve a esta revisión como una nueva. No se pierde nada."
        },
        DriveWords::Earlier => "Estás leyendo una revisión anterior.",
        DriveWords::Latest => "Volver a la última",
        DriveWords::Proposed => "La restauración espera revisión antes de aplicarse.",
        DriveWords::DocLoading => "Cargando el documento",
        DriveWords::NoPreview => "Este tipo de archivo no tiene vista previa aquí.",
        DriveWords::EmptyDoc => "Este documento está vacío.",
        DriveWords::DocFailed => "No se pudo mostrar el documento",
        DriveWords::PageOf => "Vista de página de {{name}}",
        DriveWords::ShareTitle => "Compartir «{{name}}»",
        DriveWords::FindPeople => "Añadir personas por nombre o correo",
        DriveWords::Find => "Buscar",
        DriveWords::Level => "Acceso para personas nuevas",
        DriveWords::CanView => "Puede ver",
        DriveWords::CanComment => "Puede comentar",
        DriveWords::CanEdit => "Puede editar",
        DriveWords::CanShare => "Puede compartir",
        DriveWords::Owner => "Propietario",
        DriveWords::Add => "Añadir",
        DriveWords::Invite => "Invitar a {{email}}",
        DriveWords::NobodyFound => {
            "Nadie coincide. Escribe una dirección de correo completa para invitar."
        },
        DriveWords::People => "Personas con acceso",
        DriveWords::OnlyOwner => "Solo {{owner}} tiene acceso.",
        DriveWords::Inherited => "De la carpeta {{folder}}",
        DriveWords::Remove => "Quitar",
        DriveWords::Invites => "Invitaciones",
        DriveWords::InviteWaiting => "Aún sin aceptar",
        DriveWords::InviteClaimed => "Aceptada",
        DriveWords::Links => "Enlaces públicos",
        DriveWords::NoLinks => "Sin enlace público. Quien tenga un enlace puede leer el documento.",
        DriveWords::CreateLink => "Crear un enlace público",
        DriveWords::LinkMade => "Enlace creado. Cópialo ahora: solo se muestra una vez.",
        DriveWords::CopyLink => "Copiar el enlace",
        DriveWords::LinkOpened => "Abierto {{count}} veces",
        DriveWords::LinkExpires => "Hasta el {{date}}",
        DriveWords::Revoke => "Revocar",
        DriveWords::ShareLoading => "Leyendo quién tiene acceso",
        // Why: every key is answered above; the other two tables own the rest.
        _ => "",
    }
}
