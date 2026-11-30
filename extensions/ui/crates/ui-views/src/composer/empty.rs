//! The empty session, the frame's home: one quiet line of greeting, the real
//! composer under it and the suggestions the host has to start from, which
//! the frame centres in the page. With no suggestions there is no row.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::{ComposerIntent, Dispatch, strings};
use crate::look;
use crate::transcript::RowRef;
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
    row()
        .key(format!("suggestion-{i}"))
        .role("button")
        .label(words.to_owned())
        .focusable(true)
        .min_h(look::hit(t, size))
        .px(s.md)
        .center_y()
        .radius(t.layout.radius_full)
        .border(t.layout.hairline, k.c.border_base)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, ComposerIntent::UseSuggestion(target.clone())))
        .child(
            text(words.to_owned())
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .a11y_hidden(),
        )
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
        .font(TextRole::SectionTitle.style(t, size))
        .color(k.c.text_muted)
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
    let page = col()
        .key("empty-session")
        .w_full()
        .gap(s.md)
        .items_center()
        .child(greeting)
        .child(composer);
    if suggestions.is_empty() {
        return page;
    }
    page.child(chips)
}
