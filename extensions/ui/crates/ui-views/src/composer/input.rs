//! The draft field: several lines that grow to a cap and then scroll, Enter
//! to send, Shift Enter for a new line, Up on an empty draft to edit the last
//! message, and Escape to stop a running reply. Typing "/" to open the draft
//! or "@" before a word asks the host for its command or file list, and a
//! paste asks it for a copied image. Composition (IME) and selection are
//! Rune's own field.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::{AreaDraft, TextAreaProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, TextStyle, Tx};
use systemprompt_ui_components::theme::rune_kit::{Kit, TextAreaMetrics};

use super::send_motion::SendMotionKind;
use super::strings::ComposerWords as W;
use super::suggest::{Trigger, trigger};
use super::{ComposerHost, ComposerIntent, ComposerState, SendPhase};
use crate::frame::hit_target;
use systemprompt_ui_components::locale::Catalogue;

// Why: the field grows to this many lines before it scrolls, so a long
// prompt never pushes the conversation off the page.
const MAX_LINES: usize = 8;

pub const INPUT_KEY: &str = "composer-input";

fn on_key<S: 'static>(host: ComposerHost<S>, state: &mut S, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let composer = (host.state)(state);
    let intent = match ev.key {
        // Why: Enter while an input method composes is the composition's.
        Key::Enter if composer.draft.is_composing() => return false,
        Key::Enter if !ev.mods.shift && !ev.mods.alt => {
            if !composer.can_send() {
                // Why: an empty Enter shakes the composer and keeps focus
                // where it is; a send in flight does neither.
                if composer.is_empty() && !matches!(composer.phase, SendPhase::Sending) {
                    composer.stamp(SendMotionKind::Shake, tx.clock());
                }
                return true;
            }
            composer.stamp(SendMotionKind::Launch, tx.clock());
            ComposerIntent::Send
        },
        Key::Up if host.offers.edit_last && composer.draft.text.is_empty() => {
            ComposerIntent::EditLast
        },
        Key::Escape if composer.is_streaming() => ComposerIntent::Stop,
        Key::Text(ref typed)
            if ev.mods.cmd && typed.eq_ignore_ascii_case("u") && host.offers.attach =>
        {
            ComposerIntent::Attach
        },
        // Why: the field pastes the text itself; the host takes an image.
        Key::Text(ref typed)
            if ev.mods.cmd && typed.eq_ignore_ascii_case("v") && host.offers.attach =>
        {
            (host.send)(state, ComposerIntent::PasteImage);
            return false;
        },
        _ => return false,
    };
    let sending = intent == ComposerIntent::Send;
    (host.send)(state, intent);
    if sending {
        keep_focus(tx);
    }
    true
}

// Why: "/" or "@" just typed asks for its list, when the host offers it.
fn on_change<S: 'static>(host: ComposerHost<S>, state: &mut S) {
    let intent = match trigger(&(host.state)(state).draft.text) {
        Some(Trigger::Command(_)) if host.offers.commands => ComposerIntent::Commands,
        Some(Trigger::Mention(_)) if host.offers.mentions => ComposerIntent::Mentions,
        _ => return,
    };
    (host.send)(state, intent);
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

pub(crate) fn input<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    size: SizeClass,
    host: ComposerHost<S>,
) -> El {
    let (kit, rows) = field_kit(t, size);
    let placeholder = if composer.is_streaming() {
        W::PlaceholderStreaming.text(composer.locale)
    } else {
        W::Placeholder.text(composer.locale)
    };
    let lens = host.state;
    // Why: the kit's multi-line field draws the draft's fill, edge and
    // focus ring, as every other field in the app has them.
    TextAreaProps::new(INPUT_KEY, W::Message.text(composer.locale))
        .placeholder(placeholder)
        .grow(rows, MAX_LINES)
        .bare()
        .view_with(
            t,
            &kit,
            AreaDraft::new(&composer.draft, move |state: &mut S| &mut lens(state).draft),
            move |area| {
                area.on_key(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                    on_key(host, state, ev, tx)
                })
                .on_change(move |state: &mut S, _: &mut Tx| on_change(host, state))
            },
        )
        .w_full()
}
