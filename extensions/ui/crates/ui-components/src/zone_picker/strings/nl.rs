//! The words in Dutch.

use super::ZoneWords;

#[must_use]
pub(super) const fn text(key: ZoneWords) -> &'static str {
    match key {
        ZoneWords::Search => "Tijdzones zoeken",
        ZoneWords::List => "Tijdzones",
        ZoneWords::Unlisted => "Bewaard bij dit schema, niet in de lijst",
        ZoneWords::NoMatch => "Geen tijdzone komt overeen met «{{search}}»",
    }
}
