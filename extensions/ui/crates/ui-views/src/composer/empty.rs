//! The empty session, the frame's home: one quiet line of greeting, the real
//! composer under it and the suggestions the host has to start from, which
//! the frame centres in the page. With no suggestions there is no row.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::{ComposerIntent, Dispatch, strings};
use crate::transcript::RowRef;
use systemprompt_ui_components::size_class::SizeClass;

fn suggestion<S: 'static>(
    t: &Tokens,
    i: usize,
    words: &str,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let target = RowRef(i.to_string());
    // Why: a suggestion is a control, the kit's pressable chip as it is: a
    // fill at the control radius with no outline (N5).
    Chip::new(format!("suggestion-{i}"), words.to_owned())
        .size(ChipSize::Md)
        .size_class(size)
        .on_press(move |state: &mut S| send(state, ComposerIntent::UseSuggestion(target.clone())))
        .build(t)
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
