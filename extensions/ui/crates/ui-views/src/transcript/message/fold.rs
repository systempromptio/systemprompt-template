//! A person's long message folded at a bound: whether it is folded, and the
//! Show more or Show less that opens it in place.

use systemprompt_ui_components::theme::rune::{El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::super::row::Ctx;
use super::super::strings::TranscriptWords as W;
use super::super::{RowRef, TranscriptIntent, TranscriptState};
use crate::look;
use systemprompt_ui_components::locale::Catalogue;

// Why: a folded message shows this many lines of body text, about twelve,
// before its edge fades and Show more offers the rest.
pub(super) const FOLD_IN_LINES: u16 = 12;
// Why: the view lays out before it measures, so a message is judged long by
// its lines at the bubble's usual measure in characters.
const MEASURE_IN_CHARS: usize = 64;

pub(crate) struct Fold {
    pub key: String,
    pub long: bool,
    pub open: bool,
}

impl Fold {
    pub(crate) fn of(state: &TranscriptState, key: &str, body: &str, on: bool) -> Self {
        let key = format!("{key}-more");
        let lines: usize = body
            .lines()
            .map(|line| line.chars().count().div_ceil(MEASURE_IN_CHARS).max(1))
            .sum();
        let long = on && lines > usize::from(FOLD_IN_LINES);
        Self {
            open: state.is_expanded(&key),
            key,
            long,
        }
    }
}

// Why: Show more or Show less under a long message's text, on the
// reasoning header's pattern: the row opens in place through the view's
// own expanded set.
pub(super) fn more<S: 'static>(ctx: &Ctx<'_, S>, fold: &Fold) -> El {
    let Ctx {
        t,
        locale: l,
        size,
        send,
        ..
    } = *ctx;
    let k = &t.kit;
    let (name, glyph) = if fold.open {
        (W::ShowLess.text(l), &glyphs::CHEVRON_DOWN)
    } else {
        (W::ShowMore.text(l), &glyphs::CARET_RIGHT)
    };
    let target = RowRef(fold.key.clone());
    row()
        .key(fold.key.clone())
        .role("button")
        .label(name)
        .expanded(fold.open)
        .focusable(true)
        .min_h(look::hit(t, size))
        .gap(t.layout.space.xs)
        .center_y()
        .on_press(move |state: &mut S| send(state, TranscriptIntent::ToggleRow(target.clone())))
        .child(icon(glyph, t.icons.sm).color(k.c.icon_muted).a11y_hidden())
        .child(
            text(name)
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .a11y_hidden(),
        )
}
