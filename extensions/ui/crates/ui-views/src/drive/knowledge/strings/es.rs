//! Knowledge's words in Spanish.

use super::KnowledgeWords;

#[must_use]
pub(super) const fn text(key: KnowledgeWords) -> &'static str {
    match key {
        KnowledgeWords::Knowledge => "Conocimiento",
        KnowledgeWords::Description => {
            "Documentos de referencia guardados en el Drive: una carpeta por tema, un documento por idioma."
        },
        KnowledgeWords::Back => "Volver al Brain",
        KnowledgeWords::AllFolders => "Todas las carpetas",
        KnowledgeWords::Tree => "Carpetas de conocimiento",
        KnowledgeWords::Loading => "Cargando las carpetas de conocimiento",
        KnowledgeWords::EmptyTitle => "Aún no hay carpetas de conocimiento",
        KnowledgeWords::EmptyLine => {
            "Una carpeta de conocimiento es una carpeta del Drive con un documento por idioma, con nombres como guia.en.md o guia.es.md."
        },
        KnowledgeWords::EmptyFolder => "Esta carpeta aún no tiene ningún documento que leer.",
        KnowledgeWords::DeniedTitle => "Sin acceso al conocimiento",
        KnowledgeWords::Denied => "Tu cuenta no puede leer estas carpetas del Drive.",
        KnowledgeWords::NextDenied => "Pide acceso a quien comparte la carpeta.",
        KnowledgeWords::DocumentDenied => "No puedes leer este documento.",
        KnowledgeWords::Unavailable => "Conocimiento no disponible",
        KnowledgeWords::NextLoad => "Comprueba la conexión y vuelve a intentarlo.",
        KnowledgeWords::Retry => "Reintentar",
        KnowledgeWords::Choose => "Elige una carpeta para leer su documento.",
        KnowledgeWords::DocLoading => "Cargando el documento",
        KnowledgeWords::Document => "Documento",
        KnowledgeWords::NotTranslated => {
            "Aún no está traducido al {{wanted}}; se muestra en {{shown}}."
        },
        KnowledgeWords::Languages => "Idiomas: {{list}}",
        KnowledgeWords::Access => "Acceso",
        KnowledgeWords::YourAccess => "Tu acceso: {{level}}",
        KnowledgeWords::NoLevel => "Tu nivel de acceso no consta.",
        KnowledgeWords::ReadOnly => {
            "Solo quien puede compartir esta carpeta puede cambiar quién tiene acceso."
        },
        KnowledgeWords::ManageAccess => "Gestionar el acceso en el Drive",
        KnowledgeWords::Person => "{{name}}, {{level}}",
        KnowledgeWords::Through => "{{name}}, {{level}}, por una carpeta superior",
        KnowledgeWords::Truncated => "El documento continúa en el Drive.",
        KnowledgeWords::NodeLabel => "{{name}}, {{languages}}",
        KnowledgeWords::LanguageEn => "inglés",
        KnowledgeWords::LanguageEs => "español",
        KnowledgeWords::LanguageFr => "francés",
        KnowledgeWords::CmdOpen => "Abrir las carpetas de conocimiento",
        KnowledgeWords::CmdOpenNode => "Abrir la carpeta seleccionada",
        KnowledgeWords::LanguageNl => "neerlandés",
    }
}
