//! The words in French.

use super::DrawerWords;

#[must_use]
pub(super) const fn text(key: DrawerWords) -> &'static str {
    match key {
        DrawerWords::Info => "Infos",
        DrawerWords::Comments => "Commentaires",
        DrawerWords::Versions => "Versions",
        DrawerWords::Proposals => "Propositions",
        DrawerWords::LinkedChats => "Discussions liées",
        DrawerWords::Sharing => "Partage",
        DrawerWords::Drawer => "Détails du document",
        DrawerWords::Tabs => "Vues des détails du document",
    }
}
