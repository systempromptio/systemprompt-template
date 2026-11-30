//! The composer's surface and where it sits: docked at the foot of the
//! reading column above the keyboard and the safe area, or centred in an
//! empty session. Either way it carries one matched id, so moving between
//! the two is one flight.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::surface::{self, Elevation, Notch};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::{ComposerHost, ComposerIntent, ComposerState, SendPhase, chips, input, strings};
use crate::transcript::{explain, reading_column};
use systemprompt_ui_components::size_class::SizeClass;

pub const COMPOSER_KEY: &str = "composer";
pub const COMPOSER_MATCH: &str = "composer/surface";

/// What the window reserves at its bottom edge: the on-screen keyboard and
/// the system's safe area, both in points.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Insets {
    pub keyboard: f32,
    pub safe_bottom: f32,
}

/// Where the composer is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Placement {
    #[default]
    Docked,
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
        SendPhase::Streaming if composer.is_empty() => {
            (strings::STOP, ComposerIntent::Stop, false, false)
        },
        SendPhase::Sending => (strings::SENDING, ComposerIntent::Send, true, true),
        _ => (
            strings::SEND,
            ComposerIntent::Send,
            false,
            composer.is_empty(),
        ),
    };
    ButtonProps::new("send", label)
        .kind(ButtonKind::Primary)
        .busy(busy)
        .disabled(disabled)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .min_h(size.hit_target(t))
}

fn surface<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    size: SizeClass,
    host: ComposerHost<S>,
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
        el = el.child(
            Banner::new(
                "send-failed",
                Tone::Danger,
                explain(cause, strings::NEXT_SEND),
            )
            .title(strings::NOT_SENT)
            .build(t)
            .live_region(LiveRegion::Assertive),
        );
    }
    if !composer.attachments.is_empty() {
        el = el.child(chips::attachments(t, &composer.attachments, size, send));
    }
    let hit = size.hit_target(t);
    let attach = IconButtonProps::new("attach", &glyphs::PLUS, strings::ATTACH)
        .kind(IconButtonKind::Ghost)
        .view(t, move |state: &mut S| send(state, ComposerIntent::Attach))
        .min_w(hit)
        .min_h(hit);
    let footer = row()
        .key("composer-footer")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(attach)
        .child(chips::model(t, composer.model.as_deref(), size, send))
        .child(row().grow(1.0))
        .child(send_button(t, composer, size, host));
    let el = el.child(input::input(t, composer, host)).child(footer);
    surface::shape(t, el, Elevation::Floating, Notch::Medium)
        .matched(COMPOSER_MATCH)
        .matched_motion(t.motion.morph)
}

pub fn composer<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    host: ComposerHost<S>,
    size: SizeClass,
    insets: Insets,
    placement: Placement,
) -> El {
    let s = &t.layout.space;
    let body = surface(t, composer, size, host);
    match placement {
        Placement::Docked => {
            let lift = insets.keyboard.max(insets.safe_bottom);
            reading_column(t, size, COMPOSER_KEY, body)
                .pt(s.xs)
                .pb(lift + s.md)
        },
        Placement::Centred => col().key(COMPOSER_KEY).w_full().child(body),
    }
}
