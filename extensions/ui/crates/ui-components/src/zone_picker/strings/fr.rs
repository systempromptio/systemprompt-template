//! The words in French.

use super::ZoneWords;

#[must_use]
pub const fn text(key: ZoneWords) -> &'static str {
    match key {
        ZoneWords::Search => "Rechercher un fuseau horaire",
        ZoneWords::List => "Fuseaux horaires",
        ZoneWords::Unlisted => "Enregistré avec cette planification, absent de la liste",
        ZoneWords::NoMatch => "Aucun fuseau horaire ne correspond à «{{search}}»",
    }
}
