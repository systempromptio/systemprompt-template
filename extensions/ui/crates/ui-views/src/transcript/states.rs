//! The transcript's states besides the conversation itself: loading drawn as
//! the conversation's own shape in placeholders (the same column, the same
//! row padding, so nothing moves when it arrives), a read that failed with
//! its cause and a retry, and offline.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::surface::{Notch, corners};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::{Dispatch, TranscriptIntent, column, strings};
use systemprompt_ui_components::size_class::SizeClass;

// Why: the placeholder conversation: a message, a three-line reply, a tool
// line and a second message, the shape a session most often opens on.
const REPLY_LINES: usize = 3;
const BUBBLE_SHARE: f32 = 0.5;

fn bubble(t: &Tokens, key: &str) -> El {
    let s = &t.layout.space;
    col().w_full().items_end().child(
        col()
            .key(key.to_owned())
            .w_frac(BUBBLE_SHARE)
            .px(s.md)
            .py(s.sm)
            .fill(t.kit.c.surface_raised)
            .corners(corners(&t.kit, Notch::Small))
            .child(
                Skeleton::new(format!("{key}-line"), strings::LOADING)
                    .build(t)
                    .a11y_hidden(),
            ),
    )
}

pub fn loading(t: &Tokens, size: SizeClass) -> El {
    let s = &t.layout.space;
    let rows = [
        ("skeleton-user", bubble(t, "skeleton-bubble"), s.md),
        (
            "skeleton-reply",
            Skeleton::new("skeleton-reply-lines", strings::LOADING)
                .lines(REPLY_LINES)
                .build(t)
                .a11y_hidden(),
            s.sm,
        ),
        (
            "skeleton-tool",
            row()
                .w_full()
                .min_h(size.hit_target(t))
                .px(s.sm)
                .center_y()
                .child(
                    Skeleton::new("skeleton-tool-line", strings::LOADING)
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
                .map(|(key, body, pad)| column::reading_column(t, size, key, body).py(pad)),
        )
}

pub fn failed<S: 'static>(t: &Tokens, cause: &str, size: SizeClass, send: Dispatch<S>) -> El {
    let retry = ButtonProps::new("retry-load", strings::RETRY_LOAD)
        .kind(ButtonKind::Primary)
        .view(t, move |state: &mut S| {
            send(state, TranscriptIntent::RetryLoad)
        })
        .min_h(size.hit_target(t));
    col()
        .key("transcript-failed")
        .w_full()
        .grow(1.0)
        .justify_center()
        .live_region(LiveRegion::Assertive)
        .child(column::reading_column(
            t,
            size,
            "failed-column",
            EmptyState::new("load-failed", strings::UNAVAILABLE)
                .icon(&glyphs::CIRCLE_X)
                .description(strings::explain(cause, strings::NEXT_LOAD))
                .action(retry)
                .build(t),
        ))
}

pub fn offline_banner(t: &Tokens, size: SizeClass) -> El {
    column::reading_column(
        t,
        size,
        "offline-column",
        Banner::new("offline", Tone::Warning, strings::OFFLINE)
            .title(strings::OFFLINE_TITLE)
            .build(t)
            .live_region(LiveRegion::Polite),
    )
    .py(t.layout.space.sm)
}

pub fn offline_empty(t: &Tokens, size: SizeClass) -> El {
    col()
        .key("transcript-offline")
        .w_full()
        .grow(1.0)
        .justify_center()
        .child(offline_banner(t, size))
}
