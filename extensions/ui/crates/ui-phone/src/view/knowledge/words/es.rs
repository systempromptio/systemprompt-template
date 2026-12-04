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
        PhoneKnowledgeWords::NotHere => "No disponible aquí",
        PhoneKnowledgeWords::Retry => "Reintentar",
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
        PhoneKnowledgeWords::NewPage => "Página nueva",
        PhoneKnowledgeWords::PageTitle => "Título",
        PhoneKnowledgeWords::NeedTitle => "Pon un título a la página.",
        PhoneKnowledgeWords::Create => "Añadir página",
        PhoneKnowledgeWords::EditPage => "Editar",
        PhoneKnowledgeWords::Body => "Texto (Markdown)",
        PhoneKnowledgeWords::Save => "Guardar",
        PhoneKnowledgeWords::Bin => "Mover a la papelera",
        PhoneKnowledgeWords::BinAsk => "¿Mover esta página a la papelera?",
        PhoneKnowledgeWords::BinBody => {
            "Sale de la base de conocimiento con las páginas que contiene. Quien gestiona el espacio puede restaurarla."
        },
        PhoneKnowledgeWords::Cancel => "Cancelar",
        PhoneKnowledgeWords::Actions => "Acciones de la página",
    }
}
