//! The Scheduled list's Compact words in Dutch.

use super::CompactWords;

#[must_use]
pub(super) const fn text(key: CompactWords) -> &'static str {
    match key {
        CompactWords::TabMine => "Mijn planningen",
        CompactWords::NewTask => "Nieuwe planning",
        CompactWords::Search => "Planningen zoeken",
        CompactWords::Loading => "Planningen laden…",
        CompactWords::Empty => {
            "Nog geen planningen. Planningen op je computer en in de cloud verschijnen hier."
        },
        CompactWords::NoMatch => "Geen planningen voldoen aan deze filters.",
        CompactWords::Offline => {
            "Je bent offline. Dit zijn de planningen van de laatste synchronisatie."
        },
        CompactWords::FailedTitle => "De planningen konden niet worden geladen.",
        CompactWords::RefusedTitle => "Planningen zijn niet voor jou beschikbaar.",
    }
}
