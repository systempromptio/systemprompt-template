//! The sheet dialog's words in English.

use super::SheetWords;

#[must_use]
pub(super) const fn text(key: SheetWords) -> &'static str {
    match key {
        SheetWords::Close => "Close",
        SheetWords::DiscardTitle => "Discard changes?",
        SheetWords::DiscardText => "What you changed here will be lost.",
        SheetWords::Discard => "Discard",
        SheetWords::Keep => "Keep editing",
    }
}
