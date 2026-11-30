//! The rows between the voices: day separators, the token count under a
//! reply that rolls as it climbs, the way to earlier history, the
//! compaction notice, and a reply that ended in an error with its way on.

use systemprompt_engine::store::{MessageError, MessageErrorKind};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::layout::Divider;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::{RollingText, glyphs};

use super::{Dispatch, RowRef, TranscriptIntent, strings};
use systemprompt_ui_components::size_class::SizeClass;

pub fn day(t: &Tokens, label: &str) -> El {
    col()
        .role("separator")
        .label(label.to_owned())
        .w_full()
        .py(t.layout.space.sm)
        .child(Divider::horizontal().label(label.to_owned()).build(t))
}

pub fn usage(t: &Tokens, total: u64) -> El {
    let k = &t.kit;
    let words = strings::tokens(total);
    row().role("text").label(words.clone()).w_full().child(
        RollingText::new("usage-count", words)
            .font(k.ty.small)
            .color(k.c.text_muted)
            .spring(t.motion.control)
            .build(k)
            .a11y_hidden(),
    )
}

pub fn earlier<S: 'static>(t: &Tokens, more: usize, size: SizeClass, send: Dispatch<S>) -> El {
    row().w_full().justify_center().child(
        ButtonProps::new("load-earlier", strings::earlier(more))
            .kind(ButtonKind::Ghost)
            .view(t, move |state: &mut S| {
                send(state, TranscriptIntent::LoadEarlier)
            })
            .min_h(size.hit_target(t)),
    )
}

pub fn compacted(t: &Tokens) -> El {
    let k = &t.kit;
    row()
        .role("note")
        .label(strings::COMPACTED)
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(
            icon(&glyphs::SPARKLE, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            text(strings::COMPACTED)
                .font(k.ty.small)
                .color(k.c.text_muted)
                .wrap()
                .a11y_hidden(),
        )
}

pub fn error<S: 'static>(
    t: &Tokens,
    message: &str,
    error: &MessageError,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let (title, next) = strings::message_error(error.kind);
    let tone = if error.kind == MessageErrorKind::Governance {
        Tone::Warning
    } else {
        Tone::Danger
    };
    let banner = Banner::new("reply-error", tone, strings::explain(&error.message, next))
        .title(title)
        .build(t)
        .live_region(LiveRegion::Assertive);
    let mut el = col().w_full().gap(t.layout.space.xs).child(banner);
    // Why: the retry is the view's own button, so it meets the hit target on
    // a phone; the banner's built-in action is a small control.
    if error.retryable {
        let target = RowRef(message.to_owned());
        el = el.child(
            row().w_full().justify_end().child(
                ButtonProps::new("retry-reply", strings::RETRY)
                    .kind(ButtonKind::Secondary)
                    .view(t, move |state: &mut S| {
                        send(state, TranscriptIntent::Retry(target.clone()));
                    })
                    .min_h(size.hit_target(t)),
            ),
        );
    }
    el
}
