//! The draft field: several lines that grow to a cap and then scroll, Enter
//! to send, Shift Enter for a new line, Up on an empty draft to edit the last
//! message, and Escape to stop a running reply. Composition (IME) and
//! selection are Rune's own field.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, Tx};
use systemprompt_ui_components::theme::rune_kit::TextArea;

use super::{ComposerHost, ComposerIntent, ComposerState, strings};

// Why: the field grows to this many lines before it scrolls, so a long
// prompt never pushes the conversation off the page.
const MAX_LINES: usize = 8;

pub const INPUT_KEY: &str = "composer-input";

fn on_key<S: 'static>(host: ComposerHost<S>, state: &mut S, ev: &KeyEvent, _: &mut Tx) -> bool {
    let composer = (host.state)(state);
    let intent = match ev.key {
        Key::Enter if !ev.mods.shift && !ev.mods.alt => {
            if !composer.can_send() {
                return true;
            }
            ComposerIntent::Send
        },
        Key::Up if composer.draft.text.is_empty() => ComposerIntent::EditLast,
        Key::Escape if composer.is_streaming() => ComposerIntent::Stop,
        _ => return false,
    };
    (host.send)(state, intent);
    true
}

pub fn input<S: 'static>(t: &Tokens, composer: &ComposerState, host: ComposerHost<S>) -> El {
    let placeholder = if composer.is_streaming() {
        strings::PLACEHOLDER_STREAMING
    } else {
        strings::PLACEHOLDER
    };
    let lens = host.state;
    TextArea::new(&composer.draft)
        .label(strings::MESSAGE)
        .placeholder(placeholder)
        .plain()
        .width(None)
        .auto_grow(1, MAX_LINES)
        .on_edit(move |state: &mut S| &mut lens(state).draft)
        .on_key(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| on_key(host, state, ev, tx))
        .build(&t.kit)
        .key(INPUT_KEY)
        .w_full()
}
