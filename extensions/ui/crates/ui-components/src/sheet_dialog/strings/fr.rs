//! The sheet dialog's words in French.

use super::SheetWords;

#[must_use]
pub(super) const fn text(key: SheetWords) -> &'static str {
    match key {
        SheetWords::Close => "Fermer",
        SheetWords::DiscardTitle => "Abandonner les modifications ?",
        SheetWords::DiscardText => "Ce que vous avez modifié ici sera perdu.",
        SheetWords::Discard => "Abandonner",
        SheetWords::Keep => "Continuer à modifier",
    }
}
