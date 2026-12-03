//! The document modes: the words in Spanish.

use super::ModesWords;

#[must_use]
pub(super) const fn text(key: ModesWords) -> &'static str {
    match key {
        ModesWords::Mode => "Vista del documento",
        ModesWords::Read => "Ver",
        ModesWords::Edit => "Editar",
        ModesWords::Source => "Markdown",
        ModesWords::NoRights => "Puedes leer este documento, pero no editarlo",
        ModesWords::Locked => "Edítalo en su origen en Git",
        ModesWords::Trashed => "Este documento está en la papelera: restáuralo para editarlo",
        ModesWords::Offline => "Para editar hace falta conexión",
        ModesWords::CmdRead => "Ver el documento",
        ModesWords::CmdEdit => "Editar el documento",
        ModesWords::CmdSource => "Mostrar el código Markdown",
    }
}
