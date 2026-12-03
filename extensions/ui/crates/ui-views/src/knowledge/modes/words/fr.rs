//! The document modes: the words in French.

use super::ModesWords;

#[must_use]
pub(super) const fn text(key: ModesWords) -> &'static str {
    match key {
        ModesWords::Mode => "Vue du document",
        ModesWords::Read => "Aperçu",
        ModesWords::Edit => "Modifier",
        ModesWords::Source => "Markdown",
        ModesWords::NoRights => "Vous pouvez lire ce document, pas le modifier",
        ModesWords::Locked => "Modifiez-le à sa source Git",
        ModesWords::Trashed => "Ce document est dans la corbeille : restaurez-le pour le modifier",
        ModesWords::Offline => "La modification demande une connexion",
        ModesWords::CmdRead => "Afficher le document",
        ModesWords::CmdEdit => "Modifier le document",
        ModesWords::CmdSource => "Afficher la source Markdown",
    }
}
