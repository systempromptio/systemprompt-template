//! The words in English.

use super::ZoneWords;

#[must_use]
pub const fn text(key: ZoneWords) -> &'static str {
    match key {
        ZoneWords::Search => "Search time zones",
        ZoneWords::List => "Time zones",
        ZoneWords::Unlisted => "Saved with this schedule, not in the list",
        ZoneWords::NoMatch => "No time zone matches «{{search}}»",
    }
}
