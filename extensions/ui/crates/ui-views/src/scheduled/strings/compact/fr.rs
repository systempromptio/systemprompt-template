//! The Scheduled list's Compact words in French.

use super::CompactWords;

#[must_use]
pub(super) const fn text(key: CompactWords) -> &'static str {
    match key {
        CompactWords::TabMine => "Mes planifications",
        CompactWords::NewTask => "Nouvelle planification",
        CompactWords::Search => "Rechercher des planifications",
        CompactWords::Loading => "Chargement des planifications…",
        CompactWords::Empty => {
            "Aucune planification pour l'instant. Celles de votre ordinateur et du cloud apparaissent ici."
        },
        CompactWords::NoMatch => "Aucune planification ne correspond à ces filtres.",
        CompactWords::Offline => {
            "Vous êtes hors ligne. Voici les planifications de la dernière synchronisation."
        },
        CompactWords::FailedTitle => "Impossible de charger les planifications.",
        CompactWords::RefusedTitle => "Les planifications ne vous sont pas accessibles.",
    }
}
