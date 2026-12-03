//! The command palette's words in English.

use super::PaletteWords;

#[must_use]
pub(super) const fn text(key: PaletteWords) -> &'static str {
    match key {
        PaletteWords::Search => "Search commands",
        PaletteWords::NoMatch => "No command matches",
        PaletteWords::Run => "to run",
        PaletteWords::Move => "to move",
        PaletteWords::Close => "to close",
    }
}
