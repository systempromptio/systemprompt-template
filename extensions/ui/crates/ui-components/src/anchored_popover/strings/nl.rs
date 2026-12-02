//! The anchored popover's words in Dutch.

use super::PopoverWords;

#[must_use]
pub(super) const fn text(key: PopoverWords) -> &'static str {
    match key {
        PopoverWords::NewComment => "Nieuwe opmerking",
        PopoverWords::Send => "Verzenden",
        PopoverWords::ReadOnly => {
            "Je kunt dit document en zijn opmerkingen lezen, maar niet schrijven."
        },
    }
}
