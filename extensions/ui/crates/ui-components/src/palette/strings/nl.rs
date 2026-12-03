//! The command palette's words in Dutch.

use super::PaletteWords;

#[must_use]
pub(super) const fn text(key: PaletteWords) -> &'static str {
    match key {
        PaletteWords::Search => "Opdrachten zoeken",
        PaletteWords::NoMatch => "Geen opdracht komt overeen",
        PaletteWords::Run => "om uit te voeren",
        PaletteWords::Move => "om te navigeren",
        PaletteWords::Close => "om te sluiten",
    }
}
