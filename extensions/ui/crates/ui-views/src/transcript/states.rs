//! The transcript's states besides the conversation itself: loading drawn in
//! placeholders as the shape of the last saved transcript when the host has
//! one (each row's kind at its measured height, bottom-aligned on the list's
//! own insets, so nothing moves when the content arrives) and a neutral
//! conversation otherwise; a read that failed with its cause and a retry; and
//! offline, which says when the shown content was saved and why the session
//! is out of reach, and what waits to send.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::surface::{self, Elevation, Notch, corners};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use systemprompt_screens::optimistic::ActionKind;

use super::state::{ShapeKind, ShapeRow};
use super::{Dispatch, TranscriptIntent, TranscriptState, clock, strings};
use crate::look;
use systemprompt_ui_components::size_class::SizeClass;

// Why: the placeholder conversation: a message, a three-line reply, a tool
// line and a second message, the shape a session most often opens on.
const REPLY_LINES: usize = 3;
const BUBBLE_SHARE: f32 = 0.5;
const MAX_LINES: u16 = 40;

fn bubble(t: &Tokens, key: &str) -> El {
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
                Skeleton::new(format!("{key}-line"), strings::LOADING)
                    .over(surface::fill(t, Elevation::Raised))
                    .build(t)
                    .a11y_hidden(),
            ),
    )
}

fn shaped(t: &Tokens, size: SizeClass, i: usize, shape: ShapeRow) -> El {
    let s = &t.layout.space;
    let key = format!("skeleton-{i}");
    let body = match shape.kind {
        ShapeKind::User => col().w_full().items_end().child(
            col()
                .w_frac(BUBBLE_SHARE)
                .h((shape.height - s.md * 2.0).max(s.none))
                .fill(look::quiet_fill(t))
                .corners(corners(t, Notch::Small)),
        ),
        ShapeKind::Reply => {
            let line = TextRole::Body.style(t, size).line_height;
            let room = shape.height - s.sm * 2.0;
            // Why: the whole lines the row held, to the nearest line, at
            // least one and at most a screenful.
            let lines = (1..=MAX_LINES)
                .take_while(|n| f32::from(*n) * line <= room + line / 2.0)
                .count()
                .max(1);
            Skeleton::new(format!("{key}-lines"), strings::LOADING)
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

pub fn loading(t: &Tokens, state: &TranscriptState, size: SizeClass) -> El {
    let s = &t.layout.space;
    if !state.shape.is_empty() {
        return col()
            .key("transcript-loading")
            .role("status")
            .label(strings::LOADING)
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
                    .map(|(i, row)| shaped(t, size, i, *row)),
            );
    }
    let rows = [
        ("skeleton-user", bubble(t, "skeleton-bubble"), s.md),
        (
            "skeleton-reply",
            Skeleton::new("skeleton-reply-lines", strings::LOADING)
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
                    Skeleton::new("skeleton-tool-line", strings::LOADING)
                        .over(surface::fill(t, Elevation::Raised))
                        .build(t)
                        .a11y_hidden(),
                ),
            s.xxs,
        ),
        ("skeleton-user-2", bubble(t, "skeleton-bubble-2"), s.md),
    ];
    col()
        .key("transcript-loading")
        .role("status")
        .label(strings::LOADING)
        .busy(true)
        .w_full()
        .grow(1.0)
        .justify_end()
        .children(
            rows.into_iter()
                .map(|(key, body, pad)| col().key(key).w_full().py(pad).child(body)),
        )
}

pub fn failed<S: 'static>(t: &Tokens, cause: &str, size: SizeClass, send: Dispatch<S>) -> El {
    let retry = ButtonProps::new("retry-load", strings::RETRY_LOAD)
        .kind(ButtonKind::Secondary)
        .view(t, move |state: &mut S| {
            send(state, TranscriptIntent::RetryLoad)
        })
        .min_h(look::hit(t, size));
    let words = format!(
        "{}. {}",
        strings::UNAVAILABLE,
        strings::explain(cause, strings::NEXT_LOAD)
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

fn line(t: &Tokens, size: SizeClass, key: &str, words: String, label: Option<String>) -> El {
    let el = text(words.clone())
        .key(key.to_owned())
        .font(TextRole::Meta.style(t, size))
        .color(t.kit.c.text_base)
        .wrap()
        .w_full();
    match label {
        Some(label) => el.role("text").label(label),
        None => el,
    }
}

// Why: the frame's connection strip is the one place that says the
// instance is out of reach (with its Retry); here the content says what it
// is: when it was saved and why, and what waits to send. A queued decision
// is drawn on its own card, where it can lapse.
pub fn offline_banner(t: &Tokens, size: SizeClass, state: &TranscriptState) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut note = col()
        .key("offline")
        .role("status")
        .label(strings::OFFLINE_TITLE)
        .live_region(LiveRegion::Polite)
        .w_full()
        .px(s.sm)
        .gap(s.xxs)
        .border_sides(
            [s.none, s.none, s.none, t.icons.stroke],
            Tone::Warning.colors(t).fg,
        );
    if let Some(saved) = &state.saved {
        let ago = strings::ago(saved.now_ms - saved.at_ms);
        let words = strings::saved(&ago);
        let label = format!("{words}, {}", clock::absolute(saved.at_ms));
        note = note
            .child(line(t, size, "offline-saved", words, Some(label)))
            .child(
                text(saved.cause.clone())
                    .key("offline-cause")
                    .font(TextRole::Meta.style(t, size))
                    .color(k.c.text_muted)
                    .wrap()
                    .w_full(),
            );
    }
    let decision = |k: ActionKind| {
        matches!(
            k,
            ActionKind::Approve | ActionKind::Deny | ActionKind::Widen
        )
    };
    match state.queue.as_ref().filter(|q| q.count > 0) {
        Some(queue) => {
            let items: Vec<&str> = queue
                .items
                .iter()
                .filter(|i| !decision(i.kind))
                .map(|i| strings::action(i.kind))
                .collect();
            note = note
                .child(line(
                    t,
                    size,
                    "offline-queue",
                    strings::queued(queue.count),
                    None,
                ))
                .child(col().key("offline-queue-items").w_full().pl(s.sm).children(
                    items.into_iter().enumerate().map(|(i, item)| {
                        line(t, size, &format!("queued-{i}"), item.to_owned(), None)
                    }),
                ));
            if queue.items.iter().any(|i| decision(i.kind)) {
                note = note.child(line(
                    t,
                    size,
                    "offline-decisions",
                    strings::DECISIONS_ON_CARDS.to_owned(),
                    None,
                ));
            }
            note = note.child(line(
                t,
                size,
                "offline-next",
                strings::QUEUE_NEXT.to_owned(),
                None,
            ));
        },
        None => {
            note = note.child(line(
                t,
                size,
                "offline-next",
                strings::OFFLINE.to_owned(),
                None,
            ))
        },
    }
    // Why: a strip of its own above the list, ruled off, so the list's top
    // fade reads as the list's and not as text under the note.
    col()
        .key("offline-column")
        .w_full()
        .py(s.sm)
        .fill(k.c.surface_raised)
        .border_sides(
            [s.none, s.none, t.layout.hairline, s.none],
            k.c.border_muted,
        )
        .child(note)
}

pub fn offline_empty(t: &Tokens, size: SizeClass, state: &TranscriptState) -> El {
    col()
        .key("transcript-offline")
        .w_full()
        .grow(1.0)
        .justify_center()
        .child(offline_banner(t, size, state))
}
