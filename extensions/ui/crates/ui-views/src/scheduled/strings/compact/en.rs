//! The Scheduled list's Compact words in English.

use super::CompactWords;

#[must_use]
pub(super) const fn text(key: CompactWords) -> &'static str {
    match key {
        CompactWords::TabMine => "My schedules",
        CompactWords::NewTask => "New schedule",
        CompactWords::Search => "Search schedules",
        CompactWords::Loading => "Loading schedules…",
        CompactWords::Empty => {
            "No schedules yet. Schedules on your computer and on Cloud both show up here."
        },
        CompactWords::NoMatch => "No schedules match these filters.",
        CompactWords::Offline => "You are offline. These are the schedules as last synced.",
        CompactWords::FailedTitle => "Could not load the schedules.",
        CompactWords::RefusedTitle => "Schedules are not available to you.",
    }
}
