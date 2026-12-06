//! The composer's surface and where it sits: docked at the foot of the
//! frame's reading column (the frame keeps it above the keyboard and the safe
//! area), or centred in an empty session; moving between the two is instant.
//! Its action row is one line at control height: attach, the model chip, a
//! spacer, the session's token use in short form (named in full in its
//! tooltip) when there is one, and Send. On a desktop Send is an arrow-up
//! icon button until a reply runs, when it is the worded Stop.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::surface::{self, Elevation};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::TextRole;
use systemprompt_ui_components::{effects, glyphs, text_field};

use super::extras::{self, ComposerExtras};
use super::send_motion::{self, SendMotionKind};
use super::strings::{self, ComposerWords as W};
use super::{ComposerHost, ComposerIntent, ComposerState, SendPhase, chips, effort, input};
use crate::look;
use crate::transcript::not_sent;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;

pub const COMPOSER_KEY: &str = "composer";
// Why: the composer's surface key: the model picker stands on its top edge
// so the text being written stays in view.
pub const COMPOSER_SURFACE_KEY: &str = "composer-surface";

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
    let l = composer.locale;
    // Why: Sending, Stopping and Stop draw no spinner of their own; the
    // session header's run dot is the one running indicator in the view.
    let (label, intent, disabled) = match composer.phase {
        SendPhase::Streaming => (W::Stop.text(l), ComposerIntent::Stop, false),
        SendPhase::Sending => (W::Sending.text(l), ComposerIntent::Send, true),
        SendPhase::Stopping => (W::Stopping.text(l), ComposerIntent::Stop, true),
        _ => (W::Send.text(l), ComposerIntent::Send, composer.is_empty()),
    };
    let button_size = if size.is_compact() {
        ButtonSize::Medium
    } else {
        ButtonSize::Small
    };
    // Why: a disabled Send is the kit's quiet disabled skin with no border
    // (the ghost icon button on a desktop), rather than a faded brand block
    // with white ink that reads as broken and vanishes on light.
    let kind = if disabled {
        ButtonKind::Secondary
    } else {
        ButtonKind::Primary
    };
    let sending = intent == ComposerIntent::Send;
    let pressed = intent.clone();
    // Why: a desktop's Send is the arrow icon (its label is the name and the
    // tooltip); Stop and Stopping stay worded, since an interruption must
    // say what it does.
    let button = if sending && !size.is_compact() {
        let height = look::control_height(t, size);
        IconButtonProps::new("send", &glyphs::ARROW_UP, label)
            .kind(if disabled {
                IconButtonKind::Ghost
            } else {
                IconButtonKind::Primary
            })
            .disabled(disabled)
            .view(t, move |state: &mut S| send(state, intent.clone()))
            .w(height)
            .h(height)
    } else {
        worded(
            t,
            label,
            (kind, button_size, disabled),
            size,
            move |state: &mut S| {
                send(state, intent.clone());
            },
        )
    };
    if disabled {
        return button;
    }
    let lens = host.state;
    button.on_press_tx(move |state: &mut S, tx| {
        if sending {
            lens(state).stamp(SendMotionKind::Launch, tx.clock());
        }
        send(state, pressed.clone());
        if sending {
            input::keep_focus(tx);
        }
    })
}

fn worded<S: 'static>(
    t: &Tokens,
    label: &str,
    (kind, button_size, disabled): (ButtonKind, ButtonSize, bool),
    size: SizeClass,
    press: impl Fn(&mut S) + 'static,
) -> El {
    ButtonProps::new("send", label)
        .kind(kind)
        .size(button_size)
        .disabled(disabled)
        .view(t, press)
        .min_h(look::control_height(t, size))
        .min_w(look::control_height(t, size))
}

// Why: the words are short and labelled (`24.6k tokens`); the exact
// count is in the tooltip and the name.
fn meter(t: &Tokens, l: Locale, tokens: u64, size: SizeClass) -> El {
    let label = strings::tokens_label(l, tokens);
    text(strings::tokens(l, tokens))
        .key("composer-meter")
        .role("text")
        .label(label.clone())
        .help(label)
        .font(look::tabular(TextRole::Meta.style(t, size)))
        .color(t.kit.c.text_muted)
        .truncate()
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn surface<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    size: SizeClass,
    host: ComposerHost<S>,
    more: &ComposerExtras,
) -> El {
    let s = &t.layout.space;
    let send = host.send;
    let l = composer.locale;
    // Why: a phone keeps its tight card; a desktop's field gets generous
    // room around it, so the composer reads light rather than boxed.
    let (top, bottom, gap) = if size.is_compact() {
        (s.sm, s.xs, s.xs)
    } else {
        (s.md, s.sm, s.sm)
    };
    let mut el = col()
        .key(COMPOSER_SURFACE_KEY)
        .role("group")
        .label(W::Composer.text(l))
        .w_full()
        .px(s.md)
        .pt(top)
        .pb(bottom)
        .gap(gap)
        .fill(surface::fill(t, Elevation::Floating));
    if let SendPhase::Failed { cause } = &composer.phase {
        // Why: a failed send is recoverable (the draft stays), so it is the
        // quiet inline alert on the composer, not a heavy banner.
        // Why: the line says what happened and that the draft is kept; the
        // machine detail is the reply notice's, behind its Details.
        el = el.child(
            InlineNotice::new("send-failed", not_sent(cause, l))
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Assertive),
        );
    }
    // Why: a stop or retry that did nothing, and a reply the person
    // stopped, are quiet lines on the composer like a failed send.
    let note = match (&more.control_fault, &composer.phase) {
        (Some(cause), _) => Some(W::NotDone.say(l, &[("cause", cause)])),
        (None, SendPhase::Stopped) => Some(W::Stopped.text(l).to_owned()),
        _ => None,
    };
    if let Some(words) = note {
        el = el.child(
            InlineNotice::new("composer-note", words)
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Polite),
        );
    }
    if !composer.attachments.is_empty() || !composer.refused.is_empty() {
        el = el.child(chips::attachments(t, composer, size, send));
    }
    if !more.uploads.is_empty() {
        el = el.child(extras::uploads(t, l, &more.uploads, (size, send)));
    }
    if let Some(dictating) = &more.dictation {
        el = el.child(extras::dictation(t, l, dictating, size));
    }
    let height = look::control_height(t, size);
    let attach = host.offers.attach.then(|| {
        IconButtonProps::new("attach", &kit_glyphs::PLUS, W::Attach.text(l))
            .kind(IconButtonKind::Ghost)
            .view(t, move |state: &mut S| send(state, ComposerIntent::Attach))
            .w(height)
            .h(height)
            .help(W::Attach.text(l))
    });
    let mic = more
        .mic
        .then(|| extras::mic(t, l, more.listening(), (height, send)));
    let model = more
        .model_chip
        .then(|| chips::model(t, composer, size, send));
    let effort = (more.model_chip && !composer.efforts.is_empty())
        .then(|| effort::chip(t, composer, size, send));
    let levels =
        (effort.is_some() && composer.picking_effort).then(|| effort::levels(t, composer, send));
    let footer = row()
        .key("composer-footer")
        .w_full()
        .gap(s.xs)
        .center_y()
        .children(attach)
        .children(mic)
        .children(model)
        .children(effort)
        .child(row().grow(1.0))
        // Why: the figure is whole or absent; a phone's row cannot hold it
        // beside the model and Send, and its tooltip is secondary.
        .children(
            composer
                .tokens
                .filter(|_| !size.is_compact())
                .map(|n| meter(t, l, n, size)),
        )
        .child(send_motion::launch(
            t,
            composer,
            (size, more.reduced_motion),
            send_button(t, composer, size, host),
        ));
    let el = el
        .child(input::input(t, composer, size, host))
        .children(levels)
        .child(footer);
    // Why: the surface is the one soft field the draft and its toolbar
    // make: the content layer's fill over a live material, the kit field's
    // hairline at the surface radius and the keyboard's ring alone (a click
    // draws none); the draft inside it draws no box of its own.
    let el = surface::content(t, el)
        .radius(t.layout.surface_radius)
        .continuous_corners();
    let el = text_field::field_edge(t, el);
    let el = effects::drop_target(t, el, more.dropping);
    send_motion::shake(t, composer, more.reduced_motion, el)
}

pub fn composer<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    host: ComposerHost<S>,
    size: SizeClass,
    placement: Placement,
) -> El {
    composer_with(
        t,
        composer,
        host,
        (size, placement),
        &ComposerExtras::default(),
    )
}

pub fn composer_with<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    host: ComposerHost<S>,
    (size, placement): (SizeClass, Placement),
    more: &ComposerExtras,
) -> El {
    let body = surface(t, composer, size, host, more);
    let el = col().key(COMPOSER_KEY).w_full().child(body);
    match placement {
        Placement::Docked => el.pt(t.layout.space.xs),
        Placement::Centred => el,
    }
}
