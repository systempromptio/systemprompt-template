//! The composer's surface and where it sits: docked at the foot of the
//! frame's reading column (the frame keeps it above the keyboard and the safe
//! area), or centred in an empty session. Either way it carries one matched
//! id, so moving between the two is one flight. Its action row is one line at
//! control height: attach, the model chip, a spacer, the session's rolling
//! token count when there is one, and Send.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::surface::{self, Elevation, Notch};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::theme::rune_kit::{RollingText, glyphs};
use systemprompt_ui_components::typography::TextRole;

use super::{ComposerHost, ComposerIntent, ComposerState, SendPhase, chips, input, strings};
use crate::look;
use crate::transcript::explain;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;

pub const COMPOSER_KEY: &str = "composer";
pub const COMPOSER_MATCH: &str = "composer/surface";

/// Where the composer is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Placement {
    Docked,
    #[default]
    Centred,
}

fn send_button<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    size: SizeClass,
    host: ComposerHost<S>,
) -> El {
    let send = host.send;
    let (label, intent, busy, disabled) = match composer.phase {
        SendPhase::Streaming => (strings::STOP, ComposerIntent::Stop, false, false),
        SendPhase::Sending => (strings::SENDING, ComposerIntent::Send, true, true),
        _ => (
            strings::SEND,
            ComposerIntent::Send,
            false,
            composer.is_empty(),
        ),
    };
    let button_size = if size.is_compact() {
        ButtonSize::Medium
    } else {
        ButtonSize::Small
    };
    // Why: a disabled Send is the neutral button in the kit's disabled
    // state, a quiet box with dimmed dark ink, rather than a faded brand
    // block with white ink that reads as broken and vanishes on light.
    let kind = if disabled && !busy {
        ButtonKind::Secondary
    } else {
        ButtonKind::Primary
    };
    let sending = intent == ComposerIntent::Send;
    let pressed = intent.clone();
    let button = ButtonProps::new("send", label)
        .kind(kind)
        .size(button_size)
        .busy(busy)
        .disabled(disabled)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .min_h(look::control_height(t, size));
    if busy || disabled {
        return button;
    }
    button.on_press_tx(move |state: &mut S, tx| {
        send(state, pressed.clone());
        if sending {
            input::keep_focus(tx);
        }
    })
}

fn meter(t: &Tokens, tokens: u64, size: SizeClass) -> El {
    let k = &t.kit;
    let words = strings::tokens(tokens, size.is_compact());
    row()
        .key("composer-meter")
        .role("text")
        .label(strings::tokens_label(tokens))
        .center_y()
        .child(
            RollingText::new("composer-meter-count", words)
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(k.c.text_muted)
                .spring(t.motion.control)
                .build(k)
                .a11y_hidden(),
        )
}

fn surface<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    size: SizeClass,
    host: ComposerHost<S>,
    placement: Placement,
) -> El {
    let s = &t.layout.space;
    let send = host.send;
    let mut el = col()
        .key("composer-surface")
        .role("group")
        .label(strings::COMPOSER)
        .w_full()
        .px(s.md)
        .pt(s.sm)
        .pb(s.xs)
        .gap(s.xs)
        .fill(surface::fill(t, Elevation::Floating))
        .token_motion(t.motion.reflow);
    if let SendPhase::Failed { cause } = &composer.phase {
        // Why: a failed send is recoverable (the draft stays), so it is the
        // quiet inline alert on the composer, not a heavy banner.
        el = el.child(
            InlineNotice::new(
                "send-failed",
                format!(
                    "{}: {}",
                    strings::NOT_SENT,
                    explain(cause, strings::NEXT_SEND)
                ),
            )
            .size_class(size)
            .build(t)
            .live_region(LiveRegion::Assertive),
        );
    }
    if !composer.attachments.is_empty() {
        el = el.child(chips::attachments(t, &composer.attachments, size, send));
    }
    let height = look::control_height(t, size);
    let attach = IconButtonProps::new("attach", &glyphs::PLUS, strings::ATTACH)
        .kind(IconButtonKind::Ghost)
        .view(t, move |state: &mut S| send(state, ComposerIntent::Attach))
        .w(height)
        .h(height);
    let footer = row()
        .key("composer-footer")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(attach)
        .child(chips::model(
            t,
            composer.model.as_deref(),
            size,
            placement == Placement::Docked,
            send,
        ))
        .child(row().grow(1.0))
        .children(composer.tokens.map(|n| meter(t, n, size)))
        .child(send_button(t, composer, size, host));
    let el = el
        .child(input::input(t, composer, size, host))
        .child(footer);
    surface::shape(t, el, Elevation::Floating, Notch::Medium)
        .matched(COMPOSER_MATCH)
        .matched_motion(t.motion.dock_resolve)
}

pub fn composer<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    host: ComposerHost<S>,
    size: SizeClass,
    placement: Placement,
) -> El {
    let body = surface(t, composer, size, host, placement);
    let el = col().key(COMPOSER_KEY).w_full().child(body);
    match placement {
        Placement::Docked => el.pt(t.layout.space.xs),
        Placement::Centred => el,
    }
}
