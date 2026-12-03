//! The chip row under a text that names groups or people: one chip per
//! distinct reference, each pressing to open that conversation.

use super::{Reference, distinct, references_known};
use crate::chip::{Chip, ChipTone};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, row};

#[must_use]
pub fn reference_row<S: 'static, I: 'static, M: Fn(Reference) -> I + Copy + 'static>(
    t: &Tokens,
    (key, text): (&str, &str),
    size: SizeClass,
    (send, make): (fn(&mut S, I), M),
) -> Option<El> {
    let found = distinct(&references_known(text));
    if found.is_empty() {
        return None;
    }
    Some(
        row()
            .key(format!("{key}-refs"))
            .gap(t.layout.space.xs)
            .flex_wrap()
            .children(found.into_iter().enumerate().map(|(i, reference)| {
                Chip::new(format!("{key}-ref-{i}"), reference.label())
                    .tone(ChipTone::AccentSubtle)
                    .size_class(size)
                    .on_press(move |state: &mut S| send(state, make(reference.clone())))
                    .build(t)
            })),
    )
}
