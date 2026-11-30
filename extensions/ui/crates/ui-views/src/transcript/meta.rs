//! The rows between the voices: day separators, the token count under a
//! reply (one muted line in tabular figures that rolls as it climbs, shown
//! on hover or focus of its reply on a desktop and left to the inspector on
//! a phone), the way to earlier history, the
//! compaction notice, and a reply that ended in an error with its way on.

use systemprompt_engine::store::{MessageError, MessageErrorKind};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::layout::Divider;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::{RollingText, glyphs};
use systemprompt_ui_components::typography::TextRole;

use super::{Dispatch, RowRef, TranscriptIntent, strings};
use crate::look;
use systemprompt_ui_components::size_class::SizeClass;

pub fn day(t: &Tokens, label: &str) -> El {
    col()
        .role("separator")
        .label(label.to_owned())
        .w_full()
        .py(t.layout.space.sm)
        .child(Divider::horizontal().label(label.to_owned()).build(t))
}

pub fn usage(t: &Tokens, message: &str, total: u64, size: SizeClass) -> Option<El> {
    if size.is_compact() {
        return None;
    }
    let k = &t.kit;
    let words = strings::tokens(total);
    let line = row()
        .key("usage")
        .role("text")
        .label(words.clone())
        .w_full()
        // Why: the rolling digits draw a step past their box's leading
        // edge; the inset keeps them inside the transcript's clip.
        .pl(t.layout.space.xxs)
        .hover_group_shared(message.to_owned())
        .child(
            RollingText::new("usage-count", words)
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(k.c.text_muted)
                .spring(t.motion.control)
                .build(k)
                .group_opacity(0.0, 1.0)
                .group_motion(t.motion.hover, t.motion.hover)
                .a11y_hidden(),
        );
    Some(line)
}

pub fn earlier<S: 'static>(t: &Tokens, more: usize, size: SizeClass, send: Dispatch<S>) -> El {
    row().w_full().justify_center().child(
        ButtonProps::new("load-earlier", strings::earlier(more))
            .kind(ButtonKind::Ghost)
            .view(t, move |state: &mut S| {
                send(state, TranscriptIntent::LoadEarlier)
            })
            .min_h(look::hit(t, size)),
    )
}

pub fn compacted(t: &Tokens, size: SizeClass) -> El {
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
                .font(TextRole::Meta.style(t, size))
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
        CalloutTone::Warning
    } else {
        CalloutTone::Danger
    };
    let banner = Callout::new(
        "reply-error",
        tone,
        title,
        strings::explain(&error.message, next),
    )
    .size_class(size)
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
                    .min_h(look::hit(t, size)),
            ),
        );
    }
    el
}
