//! The empty session: a greeting, the composer centred in the page under it,
//! and a few suggestions to start from. The composer keeps its matched id
//! here, so the first send carries it to the dock in one flight.

use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};

use super::{ComposerIntent, Dispatch, strings};
use crate::transcript::{RowRef, reading_column};
use systemprompt_ui_components::size_class::SizeClass;

fn suggestion<S: 'static>(
    t: &Tokens,
    i: usize,
    words: &str,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let target = RowRef(i.to_string());
    let el = row()
        .key(format!("suggestion-{i}"))
        .role("button")
        .label(words.to_owned())
        .focusable(true)
        .min_h(size.hit_target(t))
        .px(s.md)
        .center_y()
        .radius(t.layout.radius_full)
        .border(
            systemprompt_ui_components::layout::hairline(t),
            k.c.border_base,
        )
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, ComposerIntent::UseSuggestion(target.clone())))
        .child(
            text(words.to_owned())
                .font(k.ty.small)
                .color(k.c.text_muted)
                .a11y_hidden(),
        );
    motion::pressable(t, el)
}

pub fn empty_session<S: 'static>(
    t: &Tokens,
    suggestions: &[String],
    composer: El,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let greeting = text(strings::GREETING)
        .key("greeting")
        .role("heading")
        .level(1)
        .font(t.headings.heading)
        .color(k.c.text_base)
        .wrap();
    let chips = row()
        .key("suggestions")
        .role("list")
        .label(strings::SUGGESTIONS)
        .w_full()
        .gap(s.xs)
        .flex_wrap()
        .justify_center()
        .children(
            suggestions
                .iter()
                .enumerate()
                .map(|(i, words)| suggestion(t, i, words, size, send)),
        );
    let body = col()
        .key("empty-body")
        .w_full()
        .gap(s.lg)
        .items_center()
        .child(greeting)
        .child(composer)
        .child(chips);
    col()
        .key("empty-session")
        .w_full()
        .grow(1.0)
        .justify_center()
        .child(reading_column(t, size, "empty-column", body))
}
