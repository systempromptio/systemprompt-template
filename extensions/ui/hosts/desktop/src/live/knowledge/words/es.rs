//! The Brain host side's words in Spanish.

use super::KnowledgeHostWords;

#[must_use]
pub(super) const fn text(key: KnowledgeHostWords) -> &'static str {
    match key {
        KnowledgeHostWords::Title => "Conocimiento",
        KnowledgeHostWords::Console => "Consola",
        KnowledgeHostWords::Downloading => "Descargando {{name}}: {{percent}} %",
        KnowledgeHostWords::DownloadingBytes => "Descargando {{name}}: {{received}} bytes",
        KnowledgeHostWords::CancelDownload => "Cancelar descarga",
        KnowledgeHostWords::Unwritable => "No se ha podido escribir el archivo en este equipo.",
        KnowledgeHostWords::NotCreatedSpace => "El espacio no se ha creado",
        KnowledgeHostWords::Access => "Acceso",
        KnowledgeHostWords::CloseAccess => "Cerrar acceso",
        KnowledgeHostWords::AddFile => "Añadir un archivo",
        KnowledgeHostWords::Untitled => "Sin título",
        KnowledgeHostWords::NewFolder => "Nueva carpeta",
        KnowledgeHostWords::NotChanged => "La base de conocimiento no se ha cambiado",
        KnowledgeHostWords::NotCreated => "El documento no se ha creado",
        KnowledgeHostWords::NotUploaded => "El archivo no se ha añadido",
        KnowledgeHostWords::NotDownloaded => "El archivo no se ha descargado",
        KnowledgeHostWords::LastCopy => "la última copia leída",
        KnowledgeHostWords::SignedOut => {
            "No hay ninguna instancia con sesión iniciada. Inicia sesión y vuelve a intentarlo."
        },
        KnowledgeHostWords::Offline => {
            "No se ha podido contactar con la instancia. Comprueba la conexión y vuelve a intentarlo."
        },
        KnowledgeHostWords::Denied => {
            "No tienes acceso a esto. Pídelo a quien gestiona el espacio."
        },
        KnowledgeHostWords::NotFound => {
            "Este documento ya no existe. El árbol se ha vuelto a leer."
        },
        KnowledgeHostWords::Conflict => "Otra persona guardó antes una versión más reciente.",
        KnowledgeHostWords::Invalid => {
            "La instancia rechazó lo introducido. Revisa los campos y vuelve a intentarlo."
        },
        KnowledgeHostWords::InvalidMove => "Un documento no puede moverse ahí.",
        KnowledgeHostWords::AssetRefused => "La instancia rechazó este archivo.",
        KnowledgeHostWords::TooLarge => "El archivo es demasiado grande para la instancia.",
        KnowledgeHostWords::SearchUnavailable => {
            "La búsqueda no está disponible en la instancia ahora mismo."
        },
        KnowledgeHostWords::AnswerUnavailable => {
            "Las respuestas no están disponibles en la instancia ahora mismo."
        },
        KnowledgeHostWords::Unreadable => "No se ha podido leer el archivo en este equipo.",
        KnowledgeHostWords::Failed => {
            "La instancia respondió algo inesperado. Vuelve a intentarlo en un momento."
        },
    }
}
