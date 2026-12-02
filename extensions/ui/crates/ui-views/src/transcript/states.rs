//! The transcript's states besides the conversation itself: loading drawn in
//! placeholders as the shape of the last saved transcript when the host has
//! one (each row's kind at its measured height, bottom-aligned on the list's
//! own insets, so nothing moves when the content arrives) and a neutral
//! conversation otherwise; and a read that failed with its cause and a
//! retry.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::surface::{self, Elevation, Notch, corners};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::state::{ShapeKind, ShapeRow};
use super::strings::{TranscriptWords as W, explain};
use super::{Dispatch, TranscriptIntent, TranscriptState};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::look;
use systemprompt_ui_components::size_class::SizeClass;

// Why: the placeholder conversation: a message, a three-line reply, a tool
// line and a second message, the shape a session most often opens on.
const REPLY_LINES: usize = 3;
const BUBBLE_SHARE: f32 = 0.5;
const MAX_LINES: u16 = 40;

fn bubble(t: &Tokens, l: Locale, key: &str) -> El {
    let s = &t.layout.space;
    col().w_full().items_end().child(
        col()
            .key(key.to_owned())
            .w_frac(BUBBLE_SHARE)
            .px(s.md)
            .py(s.sm)
            .child(
                // Why: every placeholder bar takes the one skeleton tone the
                // reply's take; a bar inside a quiet bubble fell through to
                // the kit's edge ink and read near black.
                Skeleton::new(format!("{key}-line"), W::Loading.text(l))
                    .over(surface::fill(t, Elevation::Raised))
                    .build(t)
                    .a11y_hidden(),
            ),
    )
}

fn shaped(t: &Tokens, (l, size): (Locale, SizeClass), i: usize, shape: ShapeRow) -> El {
    let s = &t.layout.space;
    let key = format!("skeleton-{i}");
    let body = match shape.kind {
        ShapeKind::User => col().w_full().items_end().child(
            col()
                .w_frac(BUBBLE_SHARE)
                .h(s.md.mul_add(-2.0, shape.height).max(s.none))
                .fill(look::quiet_fill(t))
                .corners(corners(t, Notch::Small)),
        ),
        ShapeKind::Reply => {
            let line = TextRole::Body.style(t, size).line_height;
            let room = s.sm.mul_add(-2.0, shape.height);
            // Why: the whole lines the row held, to the nearest line, at
            // least one and at most a screenful.
            let lines = (1..=MAX_LINES)
                .take_while(|n| f32::from(*n) * line <= room + line / 2.0)
                .count()
                .max(1);
            Skeleton::new(format!("{key}-lines"), W::Loading.text(l))
                .over(surface::fill(t, Elevation::Raised))
                .lines(lines)
                .build(t)
                .a11y_hidden()
        },
        ShapeKind::Tool => col()
            .w_full()
            .h(shape.height)
            .fill(look::quiet_fill(t))
            .radius(t.kit.radius.md),
        ShapeKind::Other => col(),
    };
    col()
        .key(key)
        .w_full()
        .h(shape.height)
        .min_h(shape.height)
        .justify_center()
        .clip_soft(s.none)
        .child(body)
}

pub(crate) fn loading(t: &Tokens, state: &TranscriptState, size: SizeClass) -> El {
    let s = &t.layout.space;
    let l = state.locale;
    if !state.shape.is_empty() {
        return col()
            .key("transcript-loading")
            .role("status")
            .label(W::Loading.text(l))
            .busy(true)
            .w_full()
            .grow(1.0)
            .min_h(s.none)
            .pt(s.md)
            .pb(s.md)
            .justify_end()
            .clip_soft(s.none)
            .children(
                state
                    .shape
                    .iter()
                    .enumerate()
                    .map(|(i, row)| shaped(t, (l, size), i, *row)),
            );
    }
    let rows = [
        ("skeleton-user", bubble(t, l, "skeleton-bubble"), s.md),
        (
            "skeleton-reply",
            Skeleton::new("skeleton-reply-lines", W::Loading.text(l))
                .over(surface::fill(t, Elevation::Raised))
                .lines(REPLY_LINES)
                .build(t)
                .a11y_hidden(),
            s.sm,
        ),
        (
            "skeleton-tool",
            row()
                .w_full()
                .min_h(look::hit(t, size))
                .px(s.sm)
                .center_y()
                .child(
                    Skeleton::new("skeleton-tool-line", W::Loading.text(l))
                        .over(surface::fill(t, Elevation::Raised))
                        .build(t)
                        .a11y_hidden(),
                ),
            s.xxs,
        ),
        ("skeleton-user-2", bubble(t, l, "skeleton-bubble-2"), s.md),
    ];
    col()
        .key("transcript-loading")
        .role("status")
        .label(W::Loading.text(l))
        .busy(true)
        .w_full()
        .grow(1.0)
        .justify_end()
        .children(
            rows.into_iter()
                .map(|(key, body, pad)| col().key(key).w_full().py(pad).child(body)),
        )
}

pub(crate) fn failed<S: 'static>(
    t: &Tokens,
    (l, cause): (Locale, &str),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let retry = ButtonProps::new("retry-load", W::RetryLoad.text(l))
        .kind(ButtonKind::Secondary)
        .view(t, move |state: &mut S| {
            send(state, TranscriptIntent::RetryLoad);
        })
        .min_h(look::hit(t, size));
    let words = format!(
        "{}. {}",
        W::Unavailable.text(l),
        explain(cause, W::NextLoad.text(l))
    );
    col()
        .key("transcript-failed")
        .w_full()
        .grow(1.0)
        .justify_center()
        .items_center()
        .gap(t.layout.space.sm)
        .live_region(LiveRegion::Assertive)
        .child(
            text(words.clone())
                .key("load-failed")
                .role("status")
                .label(words)
                .font(TextRole::Body.style(t, size))
                .color(t.kit.c.text_muted)
                .wrap(),
        )
        .child(retry)
}
