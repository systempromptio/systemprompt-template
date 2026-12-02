//! The anchored popover's words in English.

use super::PopoverWords;

#[must_use]
pub(super) const fn text(key: PopoverWords) -> &'static str {
    match key {
        PopoverWords::NewComment => "New comment",
        PopoverWords::Send => "Send",
        PopoverWords::ReadOnly => "You can read this document and its comments, not write them.",
    }
}
