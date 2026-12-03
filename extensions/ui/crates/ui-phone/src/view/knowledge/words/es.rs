//! The knowledge pages' words in Spanish.

use super::PhoneKnowledgeWords;

#[must_use]
pub(super) const fn text(key: PhoneKnowledgeWords) -> &'static str {
    match key {
        PhoneKnowledgeWords::Title => "Base de conocimiento",
        PhoneKnowledgeWords::Spaces => "Espacios",
        PhoneKnowledgeWords::Loading => "Cargando la base de conocimiento",
        PhoneKnowledgeWords::NoSpaces => "No hay espacios que puedas leer.",
        PhoneKnowledgeWords::Empty => "No hay documentos aquí.",
        PhoneKnowledgeWords::Failed => "No se ha podido leer la base de conocimiento.",
        PhoneKnowledgeWords::Retry => "Reintentar",
        PhoneKnowledgeWords::NotOffered => {
            "Aún no disponible en este teléfono: su cliente no tiene llamada para la base de conocimiento."
        },
        PhoneKnowledgeWords::Up => "Volver a {{place}}",
        PhoneKnowledgeWords::SpaceKind => "Espacio",
        PhoneKnowledgeWords::DocumentKind => "Documento",
        PhoneKnowledgeWords::HasPages => "Documento con páginas",
        PhoneKnowledgeWords::ReadThis => "Leer {{title}}",
        PhoneKnowledgeWords::Search => "Buscar o preguntar",
        PhoneKnowledgeWords::Searching => "Buscando",
        PhoneKnowledgeWords::SearchFailed => "La búsqueda ha fallado.",
        PhoneKnowledgeWords::NoHits => "Nada coincide con {{query}}.",
        PhoneKnowledgeWords::TextOnly => "Búsqueda solo por texto.",
        PhoneKnowledgeWords::Results => "Resultados",
        PhoneKnowledgeWords::Answer => "Respuesta",
        PhoneKnowledgeWords::Asking => "Buscando una respuesta",
        PhoneKnowledgeWords::NotFound => "No hay respuesta en los documentos que puedes leer.",
        PhoneKnowledgeWords::AnswerFailed => "No se ha podido responder.",
        PhoneKnowledgeWords::Source => "Fuente {{number}}: {{title}}",
        PhoneKnowledgeWords::Opening => "Abriendo el documento",
        PhoneKnowledgeWords::OpenFailed => "No se ha podido abrir el documento.",
        PhoneKnowledgeWords::BodyEmpty => "Este documento está vacío.",
        PhoneKnowledgeWords::Language => "Idioma",
        PhoneKnowledgeWords::ReadOnly => {
            "Solo lectura en el teléfono: su cliente no tiene llamada para guardar un documento."
        },
    }
}
