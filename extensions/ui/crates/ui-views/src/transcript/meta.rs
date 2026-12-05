//! The rows between the voices: day separators, the caption under a finished
//! reply (one muted line in tabular figures, always shown, its time to the
//! first token, its whole time and its tokens in and out, short with the
//! exact counts in its tooltip), the way to earlier history, the compaction
//! notice, and a reply that ended in an error with its way on.

use systemprompt_models::session::{MessageError, MessageErrorKind};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::layout::Divider;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::strings::errors::ErrorWords as E;
use super::strings::{self, TranscriptWords as W};
use super::{Dispatch, ReplyFigures, RowRef, TranscriptIntent, error_strings};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::look;
use systemprompt_ui_components::size_class::SizeClass;

pub(crate) fn day(t: &Tokens, label: &str) -> El {
    col()
        .role("separator")
        .label(label.to_owned())
        .w_full()
        .py(t.layout.space.sm)
        .child(Divider::horizontal().label(label.to_owned()).build(t))
}

pub(crate) fn usage(t: &Tokens, l: Locale, figures: &ReplyFigures, size: SizeClass) -> Option<El> {
    let short = strings::reply_figures(l, figures, false);
    if short.is_empty() {
        return None;
    }
    // Why: the line is short (`21.0k in`); the exact counts are its name
    // and its tooltip.
    let exact = strings::reply_figures(l, figures, true);
    let line = row()
        .key("usage")
        .role("text")
        .label(exact.clone())
        .help(exact)
        .w_full()
        .child(
            text(short)
                .key("usage-count")
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(t.kit.c.text_muted)
                .a11y_hidden(),
        );
    Some(line)
}

pub(crate) fn earlier<S: 'static>(
    t: &Tokens,
    (l, more): (Locale, usize),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    row().w_full().justify_center().child(
        ButtonProps::new("load-earlier", strings::earlier(l, more))
            .kind(ButtonKind::Ghost)
            .view(t, move |state: &mut S| {
                send(state, TranscriptIntent::LoadEarlier);
            })
            .min_h(look::hit(t, size)),
    )
}

pub(crate) fn compacted(t: &Tokens, l: Locale, size: SizeClass) -> El {
    let k = &t.kit;
    row()
        .role("note")
        .label(W::Compacted.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(
            icon(&glyphs::SPARKLE, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            text(W::Compacted.text(l))
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .wrap()
                .a11y_hidden(),
        )
}

// Why: the reply's notice says what happened in the person's words; the
// machine detail sits behind a Details disclosure, collapsed until asked
// for, keyed on the row so the transcript's own open set holds it.
pub(crate) fn error<S: 'static>(
    t: &Tokens,
    (l, key, open, retry): (Locale, &str, bool, bool),
    (message, error): (&str, &MessageError),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let read = error_strings::reading(l, error);
    let tone = if error.kind == MessageErrorKind::Governance {
        CalloutTone::Warning
    } else {
        CalloutTone::Danger
    };
    let banner = Callout::new("reply-error", tone, read.title, read.sentence)
        .size_class(size)
        .build(t)
        .live_region(LiveRegion::Assertive);
    let mut el = col().w_full().gap(t.layout.space.xs).child(banner);
    let detail = error.message.trim();
    let mut foot = row().w_full().gap(t.layout.space.xs).center_y();
    if !detail.is_empty() {
        let target = RowRef(key.to_owned());
        let (words, glyph) = if open {
            (E::HideDetails.text(l), &glyphs::CHEVRON_DOWN)
        } else {
            (E::Details.text(l), &glyphs::CARET_RIGHT)
        };
        foot = foot.child(
            ButtonProps::new("reply-error-details", words)
                .kind(ButtonKind::Ghost)
                .glyph(glyph)
                .view(t, move |state: &mut S| {
                    send(state, TranscriptIntent::ToggleRow(target.clone()));
                })
                .expanded(open)
                .min_h(look::hit(t, size)),
        );
    }
    // Why: the retry is the view's own button, so it meets the hit target on
    // a phone; the banner's built-in action is a small control. It is drawn
    // only where the host resends on Retry.
    if read.retryable && retry {
        let target = RowRef(message.to_owned());
        foot = foot.child(
            row()
                .grow(1.0)
                .min_w(t.layout.space.none)
                .justify_end()
                .child(
                    ButtonProps::new("retry-reply", W::Retry.text(l))
                        .kind(ButtonKind::Secondary)
                        .view(t, move |state: &mut S| {
                            send(state, TranscriptIntent::Retry(target.clone()));
                        })
                        .min_h(look::hit(t, size)),
                ),
        );
    }
    el = el.child(foot);
    if open && !detail.is_empty() {
        el = el.child(
            text(detail.to_owned())
                .key("reply-error-detail")
                .font(TextRole::Meta.style(t, size))
                .color(t.kit.c.text_muted)
                .wrap()
                .w_full(),
        );
    }
    el
}
