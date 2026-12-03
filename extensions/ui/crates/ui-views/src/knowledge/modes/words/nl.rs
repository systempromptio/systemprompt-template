//! The document modes: the words in Dutch.

use super::ModesWords;

#[must_use]
pub(super) const fn text(key: ModesWords) -> &'static str {
    match key {
        ModesWords::Mode => "Documentweergave",
        ModesWords::Read => "Weergave",
        ModesWords::Edit => "Bewerken",
        ModesWords::Source => "Markdown",
        ModesWords::NoRights => "Je kunt dit document lezen, niet bewerken",
        ModesWords::Locked => "Bewerk het in de Git-bron",
        ModesWords::Trashed => {
            "Dit document staat in de prullenbak: zet het terug om het te bewerken"
        },
        ModesWords::Offline => "Bewerken vraagt een verbinding",
        ModesWords::CmdRead => "Het document bekijken",
        ModesWords::CmdEdit => "Het document bewerken",
        ModesWords::CmdSource => "De Markdown-bron tonen",
    }
}
