//! A comment body's words in Dutch.

use super::BodyWords;

#[must_use]
pub(super) const fn text(key: BodyWords) -> &'static str {
    match key {
        BodyWords::Bullet => "\u{2022}",
        BodyWords::SharedAsCommenter => "{{names}} krijgt toegang om op dit document te reageren.",
        BodyWords::CannotShare => {
            "{{names}} kan dit document niet zien, en alleen wie het kan delen kan diegene noemen. Vraag een eigenaar om het te delen."
        },
    }
}
