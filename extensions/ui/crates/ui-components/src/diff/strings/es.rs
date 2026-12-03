//! The diff view's words in Spanish.

use super::DiffWords;

#[must_use]
pub(super) const fn text(key: DiffWords) -> &'static str {
    match key {
        DiffWords::Collapse => "Contraer archivo",
        DiffWords::Expand => "Expandir archivo",
        DiffWords::Added => "Añadido",
        DiffWords::Deleted => "Eliminado",
        DiffWords::Renamed => "Renombrado",
        DiffWords::Copied => "Copiado",
    }
}
