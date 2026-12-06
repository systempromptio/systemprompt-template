//! A comment body's words in Spanish.

use super::BodyWords;

#[must_use]
pub(super) const fn text(key: BodyWords) -> &'static str {
    match key {
        BodyWords::Bullet => "\u{2022}",
        BodyWords::SharedAsCommenter => "{{names}} tendrá acceso para comentar este documento.",
        BodyWords::CannotShare => {
            "{{names}} no puede ver este documento y solo quien puede compartirlo puede mencionarle. Pide a un propietario que lo comparta."
        },
    }
}
