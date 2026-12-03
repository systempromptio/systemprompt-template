//! The language switch: the words in Spanish.

use super::LanguageWords;

#[must_use]
pub(super) const fn text(key: LanguageWords) -> &'static str {
    match key {
        LanguageWords::Language => "Idioma",
        LanguageWords::Missing => "{{language}}, sin escribir aún",
        LanguageWords::Fallback => {
            "Aún no hay versión en {{asked}}. Estás leyendo la versión en {{shown}}."
        },
        LanguageWords::CreateFrom => "Escribir la versión en {{asked}} a partir de la de {{shown}}",
        LanguageWords::Creating => "Creando la versión en {{asked}}",
        LanguageWords::NoRights => "Tu acceso te permite leerlo, no añadir un idioma",
        LanguageWords::CmdOpen => "Elegir el idioma",
        LanguageWords::CmdClose => "Cerrar la lista de idiomas",
        LanguageWords::CmdChoose => "Leer otro idioma",
        LanguageWords::CmdCreate => "Escribir este idioma a partir de otro",
    }
}
