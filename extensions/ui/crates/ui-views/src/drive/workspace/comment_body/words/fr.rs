//! A comment body's words in French.

use super::BodyWords;

#[must_use]
pub(super) const fn text(key: BodyWords) -> &'static str {
    match key {
        BodyWords::Bullet => "\u{2022}",
        BodyWords::SharedAsCommenter => "{{names}} pourra commenter ce document.",
        BodyWords::CannotShare => {
            "{{names}} ne peut pas voir ce document, et seule une personne qui peut le partager peut le mentionner. Demandez à un propriétaire de le partager."
        },
    }
}
