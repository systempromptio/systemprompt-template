//! Home: the empty conversation. A greeting, a chip per admitted
//! destination with its count, and the composer, whose first send starts a
//! conversation and moves to it.

use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography::{meta, page_title};

use super::Ctx;
use super::chat::composer;
use crate::state::PhoneState;

/// Home: the greeting, the composer and the suggestions.
pub fn home(c: &Ctx<'_>, s: &PhoneState) -> El {
    let sp = &c.t.layout.space;
    let greeting = if s.home.greeting.is_empty() {
        "Hello".to_owned()
    } else {
        s.home.greeting.clone()
    };
    let chips = s.home.suggestions.iter().map(|suggestion| {
        let destination = suggestion.destination;
        let mut chip = Chip::new(
            format!("suggest-{}", destination.key()),
            suggestion.label.clone(),
        )
        .size_class(c.size)
        .on_press(move |s: &mut PhoneState| s.go(destination));
        if suggestion.count > 0 {
            chip = chip.count(suggestion.count);
        }
        chip.build(c.t)
    });
    let mut column = col()
        .key("home")
        .w_full()
        .h_full()
        .justify_center()
        .gap(sp.lg)
        .child(
            col()
                .w_full()
                .px(sp.md)
                .gap(sp.sm)
                .child(
                    page_title(c.t, c.size, greeting.clone())
                        .key("greeting")
                        .label(greeting),
                )
                .child(
                    row()
                        .key("suggestions")
                        .w_full()
                        .gap(sp.xs)
                        .flex_wrap()
                        .children(chips),
                ),
        );
    if s.admitted.chat && !s.chat.agents.is_empty() {
        column = column.child(composer(c, s, true));
    } else if s.admitted.chat {
        column = column.child(
            meta(c.t, c.size, "No agent is available to talk to yet.")
                .key("no-agents")
                .px(sp.md),
        );
    }
    column
}
