//! The words in Spanish.

use super::DrawerWords;

#[must_use]
pub(super) const fn text(key: DrawerWords) -> &'static str {
    match key {
        DrawerWords::Info => "Información",
        DrawerWords::Comments => "Comentarios",
        DrawerWords::Versions => "Versiones",
        DrawerWords::Proposals => "Propuestas",
        DrawerWords::LinkedChats => "Chats vinculados",
        DrawerWords::Sharing => "Compartir",
        DrawerWords::Drawer => "Detalles del documento",
        DrawerWords::Tabs => "Vistas de detalle del documento",
    }
}
