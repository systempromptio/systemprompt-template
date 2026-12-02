//! The words in Spanish.

use super::ZoneWords;

#[must_use]
pub(super) const fn text(key: ZoneWords) -> &'static str {
    match key {
        ZoneWords::Search => "Buscar zonas horarias",
        ZoneWords::List => "Zonas horarias",
        ZoneWords::Unlisted => "Guardada con esta programación, no está en la lista",
        ZoneWords::NoMatch => "Ninguna zona horaria coincide con «{{search}}»",
    }
}
