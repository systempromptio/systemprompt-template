//! The two voices of the conversation and the reasoning between them: the
//! person's message on a quiet raised surface at the trailing edge, the
//! assistant's reply as markdown across the column, and reasoning folded
//! under a disclosure. A streaming reply grows on the reflow token.

use systemprompt_ui_components::badge::Badge;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::surface::{Notch, corners};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::{Dispatch, RowRef, TranscriptIntent, strings};
use systemprompt_ui_components::size_class::SizeClass;

// Why: a message from the person takes at most this share of the column,
// so the two voices read apart at a glance.
const BUBBLE_SHARE: f32 = 0.82;

pub fn user(t: &Tokens, text_body: &str, files: &[String], ago: &str) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut bubble = col()
        .key("bubble")
        .shrink()
        .min_w(s.none)
        .px(s.md)
        .py(s.sm)
        .gap(s.xs)
        .fill(k.c.surface_raised)
        .corners(corners(k, Notch::Small))
        .border(
            systemprompt_ui_components::layout::hairline(t),
            k.c.border_muted,
        );
    if !text_body.is_empty() {
        bubble = bubble.child(
            text(text_body.to_owned())
                .key("user-text")
                .font(t.headings.prose)
                .color(k.c.text_base)
                .wrap(),
        );
    }
    if !files.is_empty() {
        bubble = bubble.child(
            row().key("user-files").gap(s.xs).flex_wrap().children(
                files
                    .iter()
                    .map(|name| Badge::new(name.clone()).icon(&glyphs::FILE).build(t)),
            ),
        );
    }
    col()
        .role("group")
        .label(strings::YOU)
        .w_full()
        .items_end()
        .gap(s.xxs)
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
                .font(k.ty.small)
                .color(k.c.text_muted),
        )
}

pub fn assistant<S: 'static>(t: &Tokens, key: &str, source: &str, streaming: bool) -> El {
    let reply = if source.trim().is_empty() {
        // Why: a reply that has started but has no words yet shows that it
        // is coming, in the space its first line will take.
        row()
            .key("reply-waiting")
            .h(t.kit.ty.ui.line_height)
            .center_y()
            .child(
                StatusDot::new("reply-dot", Tone::Accent, strings::REASONING_LIVE)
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
        .token_motion(t.motion.reflow)
        .child(reply);
    if streaming {
        el.live_region(LiveRegion::Polite)
    } else {
        el
    }
}

pub fn reasoning<S: 'static>(
    t: &Tokens,
    key: &str,
    source: &str,
    streaming: bool,
    open: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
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
        .min_h(size.hit_target(t))
        .gap(s.xs)
        .center_y()
        .on_press(move |state: &mut S| send(state, TranscriptIntent::ToggleRow(target.clone())))
        .child(icon(glyph, t.icons.sm).color(k.c.icon_muted).a11y_hidden())
        .child(
            text(name)
                .font(k.ty.small_medium)
                .color(k.c.text_muted)
                .a11y_hidden(),
        );
    if streaming {
        header = header.child(
            StatusDot::new("reasoning-dot", Tone::Accent, name)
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
                .font(k.ty.small)
                .color(k.c.text_muted)
                .wrap()
                .w_full()
                .pl(t.icons.sm + s.xs)
                .pb(s.xs),
        );
    }
    systemprompt_ui_components::motion::disclosure(t, el.clip_soft(s.none))
}
