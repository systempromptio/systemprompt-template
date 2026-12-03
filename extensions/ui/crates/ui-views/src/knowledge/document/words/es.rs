//! The knowledge document page: the words in Spanish.

use super::DocumentWords;

#[must_use]
pub(super) const fn text(key: DocumentWords) -> &'static str {
    match key {
        DocumentWords::Page => "Documento",
        DocumentWords::Crumbs => "Dónde está este documento",
        DocumentWords::Properties => "Propiedades",
        DocumentWords::ShowProperties => "Mostrar las propiedades",
        DocumentWords::HideProperties => "Ocultar las propiedades",
        DocumentWords::NoProperties => "Este espacio no declara propiedades.",
        DocumentWords::Property => "{{name}}: {{value}}",
        DocumentWords::Yes => "Sí",
        DocumentWords::No => "No",
        DocumentWords::NotSet => "Sin valor",
        DocumentWords::Revision => "Revisión {{number}}, editada por {{who}} {{ago}}",
        DocumentWords::RevisionAnon => "Revisión {{number}}, editada {{ago}}",
        DocumentWords::Files => "Archivos",
        DocumentWords::File => "{{name}}, {{size}} KB",
        DocumentWords::Image => "Imagen {{name}}, {{size}} KB",
        DocumentWords::EmptyBody => "Este documento aún no tiene texto.",
        DocumentWords::Loading => "Cargando el documento",
        DocumentWords::Offline => "Estás sin conexión. Es la copia de tu última visita.",
        DocumentWords::Refused => "No puedes abrir este documento",
        DocumentWords::Failed => "El documento no se cargó",
        DocumentWords::Retry => "Reintentar",
        DocumentWords::NoDocumentTitle => "Ningún documento abierto",
        DocumentWords::NoDocument => "Elige un documento en el árbol.",
        DocumentWords::Title => "Título",
        DocumentWords::Editor => "Editar el Markdown",
        DocumentWords::Body => "Texto del documento",
        DocumentWords::Source => "Código Markdown",
        DocumentWords::Save => "Guardar",
        DocumentWords::Cancel => "Cancelar",
        DocumentWords::Clean => "Sin cambios",
        DocumentWords::Dirty => "Cambios sin guardar",
        DocumentWords::Saving => "Guardando",
        DocumentWords::Saved => "Guardado",
        DocumentWords::SaveFailed => "No se pudo guardar",
        DocumentWords::SaveOffline => {
            "Para guardar hace falta conexión. Tus cambios se quedan aquí hasta que vuelvas a estar en línea."
        },
        DocumentWords::ConflictTitle => "Alguien guardó una versión más reciente",
        DocumentWords::Conflict => {
            "{{who}} guardó la revisión {{number}} {{ago}}, mientras editabas."
        },
        DocumentWords::ConflictNext => {
            "Conserva la tuya para guardar encima, o carga la suya y pierde tus cambios."
        },
        DocumentWords::Someone => "Alguien",
        DocumentWords::KeepMine => "Conservar mi versión",
        DocumentWords::TakeTheirs => "Cargar su versión",
        DocumentWords::DiscardTitle => "¿Descartar tus cambios?",
        DocumentWords::DiscardText => "Se pierden tus cambios en este documento.",
        DocumentWords::Discard => "Descartar",
        DocumentWords::KeepEditing => "Seguir editando",
        DocumentWords::CmdCrumb => "Ir a una carpeta superior",
        DocumentWords::CmdProperties => "Mostrar u ocultar las propiedades",
        DocumentWords::CmdFlag => "Cambiar una propiedad de sí o no",
        DocumentWords::CmdOpenChoice => "Elegir el valor de una propiedad",
        DocumentWords::CmdCloseChoice => "Cerrar las opciones de la propiedad",
        DocumentWords::CmdChoose => "Fijar el valor de la propiedad",
        DocumentWords::CmdTag => "Añadir o quitar una etiqueta",
        DocumentWords::CmdFile => "Abrir un archivo del documento",
        DocumentWords::CmdSave => "Guardar el documento",
        DocumentWords::CmdDiscard => "Cancelar la edición",
        DocumentWords::CmdConfirmDiscard => "Descartar los cambios",
        DocumentWords::CmdKeepEditing => "Volver a la edición",
        DocumentWords::CmdKeepMine => "Conservar mi versión y guardar",
        DocumentWords::CmdTakeTheirs => "Cargar la versión más reciente",
        DocumentWords::CmdRetry => "Volver a cargar el documento",
    }
}
