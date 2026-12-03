//! The split layout's words in Spanish.

use super::SplitWords;

#[must_use]
pub(super) const fn text(key: SplitWords) -> &'static str {
    match key {
        SplitWords::Sidebar => "Barra lateral",
        SplitWords::Inspector => "Inspector",
        SplitWords::ResizeSidebar => "Cambiar el tamaño de la barra lateral",
        SplitWords::ResizeInspector => "Cambiar el tamaño del inspector",
    }
}
