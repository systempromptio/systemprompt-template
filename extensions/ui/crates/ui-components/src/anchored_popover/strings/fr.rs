//! The anchored popover's words in French.

use super::PopoverWords;

#[must_use]
pub(super) const fn text(key: PopoverWords) -> &'static str {
    match key {
        PopoverWords::NewComment => "Nouveau commentaire",
        PopoverWords::Send => "Envoyer",
        PopoverWords::ReadOnly => {
            "Vous pouvez lire ce document et ses commentaires, pas les écrire."
        },
    }
}
