//! The knowledge base's words in Spanish.

use super::KnowledgeWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: KnowledgeWords) -> &'static str {
    match key {
        KnowledgeWords::Title => "Brain",
        KnowledgeWords::Description => {
            "Documentación de Odoo Knowledge, en los espacios que tu usuario de Odoo puede abrir."
        },
        KnowledgeWords::Search => "Buscar en el conocimiento",
        KnowledgeWords::SearchHint => {
            "Haz una pregunta completa, por ejemplo «cuánto tiempo se guardan las copias»."
        },
        KnowledgeWords::SearchEmpty => {
            "Ningún documento coincide. Prueba con una pregunta, por ejemplo «cuánto tiempo se guardan las copias»."
        },
        KnowledgeWords::SearchResults => "Resultados de la búsqueda",
        KnowledgeWords::Tree => "Documentos",
        KnowledgeWords::FooterTitle => "Odoo Knowledge",
        KnowledgeWords::FooterText => "Como {{user}}. Ves lo que puede ver tu usuario de Odoo.",
        KnowledgeWords::Access => "Acceso",
        KnowledgeWords::Edit => "Editar",
        KnowledgeWords::EditLocked => "Edítalo en su origen en Git",
        KnowledgeWords::EditNoRights => "Puedes leer este documento, pero no editarlo",
        KnowledgeWords::Save => "Guardar",
        KnowledgeWords::Cancel => "Cancelar",
        KnowledgeWords::Source => "Código Markdown",
        KnowledgeWords::Editor => "Editar el Markdown",
        KnowledgeWords::Mode => "Vista del documento",
        KnowledgeWords::ModeView => "Ver",
        KnowledgeWords::ModeMarkdown => "Markdown",
        KnowledgeWords::Language => "Idioma",
        KnowledgeWords::OriginManaged => "Git",
        KnowledgeWords::OriginMirror => "Git, solo lectura",
        KnowledgeWords::OriginNative => "Nativo",
        KnowledgeWords::MetaType => "Tipo",
        KnowledgeWords::MetaOwner => "Responsable",
        KnowledgeWords::MetaCanon => "Estado canónico",
        KnowledgeWords::MetaUpdated => "Actualizado",
        KnowledgeWords::CanonVerified => "Verificado hasta el {{date}}",
        KnowledgeWords::CanonDraft => "Borrador, nadie lo ha firmado aún",
        KnowledgeWords::CanonSource => "Lo mantiene su origen",
        KnowledgeWords::NoticeSaved => "Guardado en Odoo.",
        KnowledgeWords::NoticeSavedText => {
            "La última edición llega a {{repo}} con la próxima publicación programada. No tienes que hacer nada."
        },
        KnowledgeWords::NoticeMirror => "Copia de Git, solo lectura.",
        KnowledgeWords::NoticeMirrorText => {
            "Edítalo en su origen: {{repo}}. Odoo recoge el cambio en la próxima sincronización."
        },
        KnowledgeWords::AccessLede => {
            "Odoo Knowledge decide quién puede abrir y cambiar este documento. Tú: {{role}}."
        },
        KnowledgeWords::AccessMirror => {
            "Solo lectura para todos en Odoo, porque el documento es una copia de Git. Los permisos de escritura se gestionan en el repositorio."
        },
        KnowledgeWords::AccessInherited => "Heredado",
        KnowledgeWords::AccessExplicit => "Explícito",
        KnowledgeWords::AccessFromSpace => "De {{space}}",
        KnowledgeWords::AccessFromDoc => "Puesto en este documento",
        KnowledgeWords::AccessRole => "Acceso de {{group}}",
        KnowledgeWords::AccessShare => "Compartir con un grupo",
        KnowledgeWords::RoleRead => "Puede leer",
        KnowledgeWords::RoleEdit => "Puede editar",
        KnowledgeWords::Loading => "Cargando el brain",
        KnowledgeWords::OfflineTitle => "Estás sin conexión",
        KnowledgeWords::Offline => "No se puede acceder al brain ahora mismo.",
        KnowledgeWords::NextOffline => {
            "Lo que ya se cargó sigue visible; los cambios esperan a la conexión."
        },
        KnowledgeWords::DeniedTitle => "Sin acceso",
        KnowledgeWords::Denied => "Tu cuenta no puede abrir el brain.",
        KnowledgeWords::DeniedRule => "Tu cuenta no puede abrir el brain ({{rule}}).",
        KnowledgeWords::NextDenied => "Pide acceso a un administrador.",
        KnowledgeWords::FailedTitle => "El brain no se cargó",
        KnowledgeWords::NextFailed => "Inténtalo de nuevo en un momento.",
        KnowledgeWords::Retry => "Reintentar",
        KnowledgeWords::Spaces => "Espacios",
        KnowledgeWords::TreeEmpty => "Todavía no hay espacios.",
        KnowledgeWords::TreeEmptyLine => {
            "Aquí aparecen los espacios compartidos contigo, cada uno con sus documentos."
        },
        KnowledgeWords::SpaceEmpty => "Este espacio aún no tiene documentos.",
        KnowledgeWords::ChildrenLoading => "Cargando los documentos",
        KnowledgeWords::ChildrenFailed => "Estos documentos no se cargaron.",
        KnowledgeWords::Folder => "Carpeta",
        KnowledgeWords::Document => "Documento",
        KnowledgeWords::OpenNow => "Abierto ahora",
        KnowledgeWords::ReadOnly => "Solo lectura",
        KnowledgeWords::NewDocument => "Nuevo documento",
        KnowledgeWords::NewFolder => "Nueva carpeta",
        KnowledgeWords::NewIn => "Nuevo en {{name}}",
        KnowledgeWords::Rename => "Cambiar el nombre",
        KnowledgeWords::RenameField => "Nuevo nombre para {{name}}",
        KnowledgeWords::Trash => "Mover a la papelera",
        KnowledgeWords::Restore => "Restaurar",
        KnowledgeWords::TrashTitle => "Papelera",
        KnowledgeWords::ShowTrash => "Mostrar la papelera",
        KnowledgeWords::HideTrash => "Ocultar la papelera",
        KnowledgeWords::TrashEmpty => "La papelera está vacía.",
        KnowledgeWords::TrashedFrom => "Estaba en {{space}}",
        KnowledgeWords::MoveList => "Documentos de {{space}}, arrastra uno para moverlo",
        KnowledgeWords::Expand => "Desplegar {{name}}",
        KnowledgeWords::Collapse => "Plegar {{name}}",
        KnowledgeWords::CmdOpen => "Abrir el documento",
        KnowledgeWords::CmdFocus => "Ir al documento en el árbol",
        KnowledgeWords::CmdExpand => "Desplegar la carpeta",
        KnowledgeWords::CmdCollapse => "Plegar la carpeta",
        KnowledgeWords::CmdNextRow => "Siguiente documento del árbol",
        KnowledgeWords::CmdPreviousRow => "Documento anterior del árbol",
        KnowledgeWords::CmdFirstRow => "Primer documento del árbol",
        KnowledgeWords::CmdLastRow => "Último documento del árbol",
        KnowledgeWords::CmdNewDocument => "Nuevo documento en el brain",
        KnowledgeWords::CmdNewFolder => "Nueva carpeta en el brain",
        KnowledgeWords::CmdRename => "Cambiar el nombre del documento",
        KnowledgeWords::CmdSaveRename => "Guardar el nuevo nombre",
        KnowledgeWords::CmdCancelRename => "Mantener el nombre anterior",
        KnowledgeWords::CmdTrash => "Mover el documento a la papelera",
        KnowledgeWords::CmdRestore => "Restaurar el documento",
        KnowledgeWords::CmdToggleTrash => "Mostrar u ocultar la papelera del brain",
        KnowledgeWords::CmdRetryTree => "Volver a cargar el brain",
        KnowledgeWords::CmdRetryChildren => "Volver a cargar la carpeta",
        KnowledgeWords::Ask => "Preguntar",
        KnowledgeWords::Clear => "Borrar la búsqueda",
        KnowledgeWords::Searching => "Buscando en el brain",
        KnowledgeWords::ResultCount => "{{count}} resultados",
        KnowledgeWords::ResultIn => "{{title}}, en {{space}}",
        KnowledgeWords::TextOnly => {
            "Búsqueda solo por palabras: la búsqueda por significado no está disponible ahora."
        },
        KnowledgeWords::Filters => "Filtros",
        KnowledgeWords::ShowFilters => "Mostrar los filtros",
        KnowledgeWords::HideFilters => "Ocultar los filtros",
        KnowledgeWords::AllSpaces => "Todos los espacios",
        KnowledgeWords::AnyLanguage => "Cualquier idioma",
        KnowledgeWords::AnswerTitle => "Respuesta",
        KnowledgeWords::Asking => "Escribiendo la respuesta",
        KnowledgeWords::Sources => "Fuentes",
        KnowledgeWords::Citation => "[{{number}}] {{title}}",
        KnowledgeWords::NotFoundTitle => "No hay respuesta en el brain",
        KnowledgeWords::NotFound => {
            "Ningún documento del brain responde a esto. Prueba con otras palabras o amplía los filtros."
        },
        KnowledgeWords::AnswerFailed => "No se pudo escribir la respuesta.",
        KnowledgeWords::CmdAsk => "Preguntar al brain",
        KnowledgeWords::CmdClear => "Borrar la búsqueda del brain",
        KnowledgeWords::CmdOpenResult => "Abrir el resultado",
        KnowledgeWords::CmdNextResult => "Siguiente resultado",
        KnowledgeWords::CmdPreviousResult => "Resultado anterior",
        KnowledgeWords::CmdToggleFilters => "Mostrar u ocultar los filtros de búsqueda",
        KnowledgeWords::CmdToggleSpace => "Buscar o no en un espacio",
        KnowledgeWords::CmdPickLanguage => "Buscar en un idioma",
        KnowledgeWords::CmdAnyLanguage => "Buscar en cualquier idioma",
        KnowledgeWords::CmdRetrySearch => "Buscar de nuevo",
        KnowledgeWords::PageTitle => "Conocimiento",
        KnowledgeWords::PageDescription => {
            "Los documentos de tu equipo en espacios: búscalos y pregúntales, léelos y edítalos, y elige quién ve cada uno."
        },
    }
}
