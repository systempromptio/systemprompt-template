//! The sheet dialog's words in Dutch.

use super::SheetWords;

#[must_use]
pub(super) const fn text(key: SheetWords) -> &'static str {
    match key {
        SheetWords::Close => "Sluiten",
        SheetWords::DiscardTitle => "Wijzigingen verwerpen?",
        SheetWords::DiscardText => "Wat je hier hebt gewijzigd, gaat verloren.",
        SheetWords::Discard => "Verwerpen",
        SheetWords::Keep => "Verder bewerken",
    }
}
