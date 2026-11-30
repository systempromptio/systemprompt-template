//! The two voices of the conversation and the reasoning between them: the
//! person's message on a quiet raised fill with the brand's notched corner at
//! the trailing edge, its time shown on hover or focus on a desktop and
//! always on a phone, the assistant's reply as markdown across the column,
//! and reasoning folded under a disclosure. A streaming reply grows on the
//! reflow token.

use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::surface::{Notch, corners};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::row::Ctx;
use super::{RowRef, TranscriptIntent, strings};
use crate::look;
use systemprompt_ui_components::size_class::SizeClass;

// Why: a message from the person takes at most this share of the column,
// so the two voices read apart at a glance.
const BUBBLE_SHARE: f32 = 0.8;

pub fn user(
    t: &Tokens,
    text_body: &str,
    files: &[String],
    (ago, at): (&str, &str),
    size: SizeClass,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut bubble = col()
        .key("bubble")
        .shrink()
        .min_w(s.none)
        .px(s.md)
        .py(s.sm)
        .gap(s.xs)
        .fill(look::quiet_fill(t))
        .corners(corners(t, Notch::Small));
    if !text_body.is_empty() {
        bubble = bubble.child(
            text(text_body.to_owned())
                .key("user-text")
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .wrap(),
        );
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
        .label(strings::YOU)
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
                .label(strings::sent_at(ago, at))
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(k.c.text_muted)
                .group_opacity(reveal, 1.0)
                .group_motion(t.motion.hover, t.motion.hover),
        )
}

/// An assistant reply as a row draws it: its key, the message id its hover
/// group shares, the markdown so far and whether it is still streaming.
pub struct AssistantReply<'a> {
    pub key: &'a str,
    pub message: &'a str,
    pub source: &'a str,
    pub streaming: bool,
}

pub fn assistant<S: 'static>(t: &Tokens, size: SizeClass, reply: AssistantReply<'_>) -> El {
    let AssistantReply {
        key,
        message,
        source,
        streaming,
    } = reply;
    let reply = if source.trim().is_empty() {
        // Why: a reply that has started but has no words yet shows that it
        // is coming, in the space its first line will take.
        row()
            .key("reply-waiting")
            .h(TextRole::Body.style(t, size).line_height)
            .center_y()
            .child(
                StatusDot::new("reply-dot", Tone::Info, strings::REASONING_LIVE)
                    .pulse(true)
                    .build(t),
            )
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
        .label(strings::ASSISTANT)
        .w_full()
        .busy(streaming)
        .hover_group_shared(message.to_owned())
        .token_motion(t.motion.reflow)
        .child(reply);
    if streaming {
        el.live_region(LiveRegion::Polite)
    } else {
        el
    }
}

pub fn reasoning<S: 'static>(ctx: &Ctx<'_, S>, source: &str, streaming: bool) -> El {
    let Ctx {
        t,
        key,
        open,
        size,
        send,
    } = *ctx;
    let k = &t.kit;
    let s = &t.layout.space;
    let name = if streaming {
        strings::REASONING_LIVE
    } else {
        strings::REASONING
    };
    let glyph = if open {
        &glyphs::CHEVRON_DOWN
    } else {
        &glyphs::CARET_RIGHT
    };
    let target = RowRef(key.to_owned());
    let mut header = row()
        .key(format!("toggle-{key}"))
        .role("button")
        .label(strings::toggle(name, open))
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
        header = header.child(
            StatusDot::new("reasoning-dot", Tone::Info, name)
                .pulse(true)
                .build(t),
        );
    }
    let mut el = col()
        .w_full()
        .child(systemprompt_ui_components::motion::pressable(t, header));
    if open {
        el = el.child(
            text(source.to_owned())
                .key("reasoning-text")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .wrap()
                .w_full()
                .pl(t.icons.sm + s.xs)
                .pb(s.xs),
        );
    }
    systemprompt_ui_components::motion::disclosure(t, el.clip_soft(s.none))
}
