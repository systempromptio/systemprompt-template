//! The words in English.

use super::DrawerWords;

#[must_use]
pub(super) const fn text(key: DrawerWords) -> &'static str {
    match key {
        DrawerWords::Info => "Info",
        DrawerWords::Comments => "Comments",
        DrawerWords::Versions => "Versions",
        DrawerWords::Proposals => "Proposals",
        DrawerWords::LinkedChats => "Linked chats",
        DrawerWords::Sharing => "Sharing",
        DrawerWords::Drawer => "Document details",
        DrawerWords::Tabs => "Document detail views",
    }
}
