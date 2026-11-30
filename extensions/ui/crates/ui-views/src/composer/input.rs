//! The draft field: several lines that grow to a cap and then scroll, Enter
//! to send, Shift Enter for a new line, Up on an empty draft to edit the last
//! message, and Escape to stop a running reply. Composition (IME) and
//! selection are Rune's own field.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, TextStyle, Tx};
use systemprompt_ui_components::theme::rune_kit::{Kit, TextArea, TextAreaMetrics};

use super::{ComposerHost, ComposerIntent, ComposerState, strings};
use crate::frame::hit_target;

// Why: the field grows to this many lines before it scrolls, so a long
// prompt never pushes the conversation off the page.
const MAX_LINES: usize = 8;

pub const INPUT_KEY: &str = "composer-input";

fn on_key<S: 'static>(host: ComposerHost<S>, state: &mut S, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let composer = (host.state)(state);
    let intent = match ev.key {
        Key::Enter if !ev.mods.shift && !ev.mods.alt => {
            if !composer.can_send() {
                return true;
            }
            ComposerIntent::Send
        },
        Key::Up if host.offers.edit_last && composer.draft.text.is_empty() => {
            ComposerIntent::EditLast
        },
        Key::Escape if composer.is_streaming() => ComposerIntent::Stop,
        _ => return false,
    };
    let sending = intent == ComposerIntent::Send;
    (host.send)(state, intent);
    if sending {
        keep_focus(tx);
    }
    true
}

// Why: the first send moves the composer from the centred home to the dock,
// a new element there, so focus is asked for again where it lands.
pub(super) fn keep_focus(tx: &mut Tx) {
    let ring = tx.focus_visible();
    tx.focus_when_shown(INPUT_KEY, ring);
}

// Why: a phone's field is a touch target: two lines of a leading that make
// up the theme's hit target, so an empty field is 44 pt tall and a draft
// grows from there. A desktop's starts at one line of the kit's own.
fn field_kit(t: &Tokens, size: SizeClass) -> (Kit, usize) {
    let mut kit = t.kit.clone();
    if !size.is_compact() {
        return (kit, 1);
    }
    let base = kit
        .metrics
        .text_area
        .unwrap_or_else(|| TextAreaMetrics::kit(&t.kit));
    let line = hit_target(t, size) / PHONE_ROWS as f32;
    kit.metrics.text_area = Some(TextAreaMetrics {
        style: TextStyle {
            line_height: line.max(base.style.line_px()),
            ..base.style
        },
        ..base
    });
    (kit, PHONE_ROWS)
}

// Why: the empty field's lines on a phone.
const PHONE_ROWS: usize = 2;

pub fn input<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    size: SizeClass,
    host: ComposerHost<S>,
) -> El {
    let (kit, rows) = field_kit(t, size);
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
        .auto_grow(rows, MAX_LINES)
        .on_edit(move |state: &mut S| &mut lens(state).draft)
        .on_key(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| on_key(host, state, ev, tx))
        .build(&kit)
        .key(INPUT_KEY)
        .w_full()
}
