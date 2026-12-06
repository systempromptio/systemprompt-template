//! A comment body's words in English.

use super::BodyWords;

#[must_use]
pub(super) const fn text(key: BodyWords) -> &'static str {
    match key {
        BodyWords::Bullet => "\u{2022}",
        BodyWords::SharedAsCommenter => "{{names}} will get comment access to this document.",
        BodyWords::CannotShare => {
            "{{names}} cannot see this document, and only someone who can share it can mention them. Ask an owner to share it."
        },
    }
}
