//! The words in Dutch.

use super::DrawerWords;

#[must_use]
pub(super) const fn text(key: DrawerWords) -> &'static str {
    match key {
        DrawerWords::Info => "Info",
        DrawerWords::Comments => "Opmerkingen",
        DrawerWords::Versions => "Versies",
        DrawerWords::Proposals => "Voorstellen",
        DrawerWords::LinkedChats => "Gekoppelde chats",
        DrawerWords::Sharing => "Delen",
        DrawerWords::Drawer => "Documentgegevens",
        DrawerWords::Tabs => "Weergaven van documentgegevens",
    }
}
