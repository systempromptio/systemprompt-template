//! The two voices of the conversation and the reasoning between them: the
//! person's message on one quiet fill at the surface radius, a long one
//! folded at a bound under Show more where the reader asked for that,
//! its time shown on hover or focus on a desktop and always on a phone, the
//! assistant's reply as markdown across the column under the agent's name
//! where the reader asked for it, and reasoning folded
//! under a disclosure. A streaming reply takes its words as they arrive,
//! with no motion of its own; the viewport keeps the end in view.

use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::reference::reference_row;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

mod fold;

pub(crate) use fold::Fold;

use super::row::Ctx;
use super::strings::{self, TranscriptWords as W};
use super::{RowRef, TranscriptIntent};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::look;
use systemprompt_ui_components::size_class::SizeClass;

// Why: a message from the person takes at most this share of the column,
// so the two voices read apart at a glance.
const BUBBLE_SHARE: f32 = 0.8;

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(crate) fn user<S: 'static>(
    ctx: &Ctx<'_, S>,
    text_body: &str,
    files: &[String],
    (ago, at): (&str, &str),
    fold: &Fold,
) -> El {
    let Ctx {
        t,
        locale: l,
        size,
        send,
        ..
    } = *ctx;
    let k = &t.kit;
    let s = &t.layout.space;
    let mut bubble = col()
        .key("bubble")
        .shrink()
        .min_w(s.none)
        .px(s.md)
        .py(s.sm)
        .gap(s.xs)
        .fill(k.c.layer_02)
        .radius(t.layout.surface_radius);
    if !text_body.is_empty() {
        let body = TextRole::Body.style(t, size);
        let words = text(text_body.to_owned())
            .key("user-text")
            .font(body)
            .color(k.c.text_base)
            .wrap();
        if fold.long {
            let mut window = col().key("user-text-fold").w_full().child(words);
            if !fold.open {
                window = window
                    .max_h(body.line_height * f32::from(fold::FOLD_IN_LINES))
                    .clip_fade(s.none, s.none, s.none, s.lg);
            }
            bubble = bubble.child(look::fold(t, window)).child(
                systemprompt_ui_components::motion::still(fold::more(ctx, fold)),
            );
        } else {
            bubble = bubble.child(words);
        }
        bubble = bubble.children(reference_row(
            t,
            ("user", text_body),
            size,
            (send, TranscriptIntent::OpenReference),
        ));
    }
    if !files.is_empty() {
        bubble = bubble.child(row().key("user-files").gap(s.xs).flex_wrap().children(
            files.iter().enumerate().map(|(i, name)| {
                Chip::new(format!("user-file-{i}"), name.clone())
                    .glyph(&glyphs::FILE)
                    .size_class(size)
                    .build(t)
            }),
        ));
    }
    // Why: a phone has no hover, so the time is always there; a desktop
    // shows it while the pointer or keyboard focus is on the message.
    let reveal = if size.is_compact() { 1.0 } else { 0.0 };
    col()
        .role("group")
        .label(W::You.text(l))
        .w_full()
        .items_end()
        .gap(s.xxs)
        .hover_group()
        .child(
            row()
                .key("bubble-slot")
                .w_frac(BUBBLE_SHARE)
                .justify_end()
                .child(bubble),
        )
        .child(
            text(ago.to_owned())
                .key("user-ago")
                .role("text")
                .label(W::SentAt.say(l, &[("ago", ago), ("at", at)]))
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(k.c.text_muted)
                .group_opacity(reveal, 1.0),
        )
}

#[derive(Clone, Copy)]
pub(crate) struct AssistantReply<'a> {
    pub key: &'a str,
    pub message: &'a str,
    pub source: &'a str,
    pub streaming: bool,
    pub agent: Option<&'a str>,
}

pub(crate) fn assistant<S: 'static>(
    t: &Tokens,
    (l, size): (Locale, SizeClass),
    reply: AssistantReply<'_>,
) -> El {
    let AssistantReply {
        key,
        message,
        source,
        streaming,
        agent,
    } = reply;
    let reply = if source.trim().is_empty() {
        // Why: a reply that has started but has no words yet holds the
        // space its first line will take with the same still line as the
        // pending reply; the header's run dot is the one thing that moves.
        working(t, (l, size), "reply-waiting")
    } else {
        Markdown::new(format!("{key}-md"), source.to_owned())
            .streaming(streaming)
            .selectable(true)
            // Why: Rune opens a link in the browser; one that will not open
            // leaves the text as it is, and the address stays selectable.
            .view(t, |_: &mut S, _: &str| {})
    };
    let el = col()
        .role("group")
        .label(W::Assistant.text(l))
        .w_full()
        .busy(streaming)
        .hover_group_shared(message.to_owned())
        .children(agent.map(|name| {
            text(name.to_owned())
                .key("reply-agent")
                .role("text")
                .font(TextRole::Meta.style(t, size))
                .color(t.kit.c.text_muted)
                .pb(t.layout.space.xxs)
        }))
        .child(reply);
    if streaming {
        el.live_region(LiveRegion::Polite)
    } else {
        el
    }
}

// Why: the muted line a reply shows before its first word, still: the
// header's run dot is the view's one running indicator.
fn working(t: &Tokens, (l, size): (Locale, SizeClass), key: &'static str) -> El {
    row()
        .key(key)
        .role("status")
        .label(W::Working.text(l))
        .h(TextRole::Body.style(t, size).line_height)
        .center_y()
        .child(
            text(W::Working.text(l))
                .font(TextRole::Body.style(t, size))
                .color(t.kit.c.text_muted)
                .a11y_hidden(),
        )
}

// Why: The assistant's place in the transcript from the moment a run is busy
// until its first part arrives, so the reader never faces dead air.
pub(crate) fn pending(t: &Tokens, l: Locale, size: SizeClass) -> El {
    col()
        .key(PENDING_KEY)
        .role("group")
        .label(W::Assistant.text(l))
        .w_full()
        .busy(true)
        .live_region(LiveRegion::Polite)
        .child(working(t, (l, size), "pending-line"))
}

pub(crate) const PENDING_KEY: &str = "reply-pending";

pub(crate) fn reasoning<S: 'static>(
    ctx: &Ctx<'_, S>,
    source: &str,
    (streaming, elapsed_ms): (bool, Option<i64>),
) -> El {
    let Ctx {
        t,
        locale: l,
        key,
        open,
        size,
        send,
    } = *ctx;
    let k = &t.kit;
    let s = &t.layout.space;
    let name = match (streaming, elapsed_ms) {
        (true, Some(ms)) => strings::thinking_for(l, ms),
        (true, None) => W::ReasoningLive.text(l).to_owned(),
        (false, _) => W::Reasoning.text(l).to_owned(),
    };
    let name = name.as_str();
    let glyph = if open {
        &glyphs::CHEVRON_DOWN
    } else {
        &glyphs::CARET_RIGHT
    };
    let target = RowRef(key.to_owned());
    let mut header = row()
        .key(format!("toggle-{key}"))
        .role("button")
        .label(strings::toggle(l, name, open))
        .expanded(open)
        .focusable(true)
        .min_h(look::hit(t, size))
        .gap(s.xs)
        .center_y()
        .on_press(move |state: &mut S| send(state, TranscriptIntent::ToggleRow(target.clone())))
        .child(icon(glyph, t.icons.sm).color(k.c.icon_muted).a11y_hidden())
        .child(
            text(name)
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .a11y_hidden(),
        );
    if streaming {
        header = header.child(StatusDot::new("reasoning-dot", Tone::Info, name).build(t));
    }
    let mut el = col()
        .w_full()
        .child(systemprompt_ui_components::motion::still(header));
    // Why: the fold moves its height; the words it reveals land at once.
    if open {
        el = el.child(systemprompt_ui_components::motion::still(
            text(source.to_owned())
                .key("reasoning-text")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .wrap()
                .w_full()
                .pl(t.icons.sm + s.xs)
                .pb(s.xs),
        ));
    }
    look::fold(t, el.clip_soft(s.none))
}
