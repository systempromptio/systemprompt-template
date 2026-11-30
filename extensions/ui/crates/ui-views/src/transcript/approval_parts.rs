//! The parts of an approval card below its subject: the facts the answer
//! rests on, the action row (Always allow when the request can widen, Deny
//! in the danger tone, Approve filled), the confirm step that names the exact
//! root before an Always answer, and the settled outcome that replaces the
//! actions once the request is decided, decided elsewhere or timed out.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::approval::{ApprovalPhase, Decision, PendingApproval, intent};
use super::bindings::{APPROVE_KEYS, DENY_KEYS};
use super::{Dispatch, TranscriptIntent, strings};
use crate::look::{self, DangerAction};
use systemprompt_ui_components::size_class::SizeClass;

// Why: each button has a fixed width, so a spinner or a disabled answer
// changes nothing beside it: three tall rows on a desktop, half the card
// each on a phone.
const BUTTON_IN_ROWS: f32 = 3.0;

// Why: a fact's label column, as a share of the card, so the values of
// every fact start on one edge.
const LABEL_SHARE: f32 = 0.34;

fn fact(t: &Tokens, key: &str, label: &str, value: String, mono: bool) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let font = if mono { k.ty.mono } else { k.ty.small };
    row()
        .key(key.to_owned())
        .role("text")
        .label(format!("{label}: {value}"))
        .w_full()
        .gap(s.sm)
        .child(
            text(label.to_owned())
                .font(k.ty.small)
                .color(k.c.text_muted)
                .w_frac(LABEL_SHARE)
                .wrap()
                .a11y_hidden(),
        )
        .child(
            text(value)
                .font(font)
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .wrap()
                .a11y_hidden(),
        )
}

pub fn facts(t: &Tokens, approval: &PendingApproval) -> El {
    let mut el = col()
        .key("approval-facts")
        .w_full()
        .gap(t.layout.space.xxs)
        .py(t.layout.space.xxs);
    if let Some(rule) = &approval.facts.rule {
        el = el.child(fact(
            t,
            "fact-rule",
            strings::FACT_RULE,
            rule.clone(),
            false,
        ));
    }
    el = el.child(fact(
        t,
        "fact-grant",
        strings::FACT_GRANT,
        strings::GRANT_ONCE.to_owned(),
        false,
    ));
    if let Some(ms) = approval.facts.lapses_in_ms {
        el = el.child(fact(
            t,
            "fact-lapses",
            strings::FACT_LAPSES,
            strings::lapses(ms),
            false,
        ));
    }
    el
}

struct Answer<'a> {
    key: String,
    label: &'static str,
    name: String,
    keys: &'static str,
    busy: bool,
    disabled: bool,
    make: fn(super::RowRef) -> TranscriptIntent,
    call: &'a str,
}

fn slot<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    answer: Answer<'_>,
    danger: bool,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let height = look::control_height(t, size);
    let pressed = intent(answer.make, answer.call);
    let on_press = move |state: &mut S| send(state, pressed.clone());
    let button = if danger {
        look::danger_action(
            t,
            DangerAction {
                key: answer.key.clone(),
                label: answer.label,
                name: answer.name,
                busy: answer.busy,
                disabled: answer.disabled,
                height,
            },
            on_press,
        )
    } else {
        ButtonProps::new(answer.key.clone(), answer.label)
            .kind(ButtonKind::Primary)
            .busy(answer.busy)
            .disabled(answer.disabled)
            .view(t, on_press)
            .min_h(height)
            .label(answer.name)
    };
    let slot = row()
        .key(format!("{}-slot", answer.key))
        .gap(s.xs)
        .center_y();
    if size.is_compact() {
        slot.grow(1.0).child(button.w_full())
    } else {
        slot.child(look::keycaps(
            t,
            format!("{}-keys", answer.key),
            answer.keys,
        ))
        .child(button.w(t.layout.row_tall * BUTTON_IN_ROWS))
    }
}

fn always_link<S: 'static>(
    t: &Tokens,
    call: &str,
    size: SizeClass,
    busy: bool,
    send: Dispatch<S>,
) -> El {
    let pressed = intent(TranscriptIntent::AlwaysAllow, call);
    ButtonProps::new(format!("approval-always-{call}"), strings::ALWAYS)
        .kind(ButtonKind::Secondary)
        .disabled(busy)
        .view(t, move |state: &mut S| send(state, pressed.clone()))
        .min_h(look::hit(t, size))
        .label(strings::ALWAYS_NAMED)
}

pub fn actions<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    widen: bool,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let call = approval.call.as_str();
    let title = approval.request.title.trim();
    let phase = &approval.phase;
    let busy = phase.in_flight();
    let denying = matches!(phase, ApprovalPhase::Denying);
    let approving = matches!(phase, ApprovalPhase::Approving);
    let deny = Answer {
        key: format!("deny-{call}"),
        label: strings::DENY,
        name: strings::deny_named(title),
        keys: DENY_KEYS,
        busy: denying,
        disabled: busy && !denying,
        make: TranscriptIntent::Deny,
        call,
    };
    let approve = Answer {
        key: format!("approve-{call}"),
        label: strings::APPROVE,
        name: strings::approve_named(title),
        keys: APPROVE_KEYS,
        busy: approving,
        disabled: busy && !approving,
        make: TranscriptIntent::Approve,
        call,
    };
    let pair = row()
        .key("approval-actions")
        .w_full()
        .gap(s.sm)
        .justify_end()
        .child(slot(t, size, deny, true, send))
        .child(slot(t, size, approve, false, send));
    let mut el = col().key("approval-foot").w_full().gap(s.xs);
    if widen && approval.root().is_some() {
        el = el.child(row().w_full().child(always_link(t, call, size, busy, send)));
    }
    el.child(pair)
}

pub fn widen_confirm<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let call = approval.call.as_str();
    let root = approval.root().unwrap_or_default();
    let busy = matches!(approval.phase, ApprovalPhase::ApprovingAlways);
    let height = look::control_height(t, size);
    let cancel_intent = intent(TranscriptIntent::CancelAlways, call);
    let cancel = ButtonProps::new(format!("cancel-always-{call}"), strings::CANCEL)
        .kind(ButtonKind::Secondary)
        .disabled(busy)
        .view(t, move |state: &mut S| send(state, cancel_intent.clone()))
        .min_h(height);
    let confirm_intent = intent(TranscriptIntent::ApproveAlways, call);
    let confirm = ButtonProps::new(format!("approve-always-{call}"), strings::ALWAYS_CONFIRM)
        .kind(ButtonKind::Primary)
        .busy(busy)
        .view(t, move |state: &mut S| send(state, confirm_intent.clone()))
        .min_h(height)
        .label(strings::always_named(&root));
    let (cancel, confirm) = if size.is_compact() {
        (cancel.grow(1.0), confirm.grow(1.0))
    } else {
        let w = t.layout.row_tall * BUTTON_IN_ROWS;
        (cancel.w(w), confirm.w(w))
    };
    col()
        .key("always-confirm")
        .role("group")
        .label(strings::ALWAYS_TITLE)
        .w_full()
        .gap(s.xs)
        .child(
            text(strings::widens(&approval.request.permission))
                .key("always-question")
                .font(k.ty.ui)
                .color(k.c.text_base)
                .wrap()
                .w_full(),
        )
        .child(
            text(root)
                .key("always-root")
                .font(k.ty.mono)
                .color(k.c.text_base)
                .wrap()
                .w_full()
                .px(s.sm)
                .py(s.xs)
                .radius(k.radius.sm)
                .fill(look::quiet_fill(t)),
        )
        .child(
            row()
                .key("always-actions")
                .w_full()
                .gap(s.sm)
                .justify_end()
                .child(cancel)
                .child(confirm),
        )
}

// Why: the outcome takes the action row's height, so a card that lands
// decided keeps its size through the flight that carries it.
pub fn outcome(t: &Tokens, phase: &ApprovalPhase, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (tone, glyph, words) = match phase {
        ApprovalPhase::Decided(decision) => (
            tone(*decision),
            glyph(*decision),
            strings::decided(*decision),
        ),
        ApprovalPhase::DecidedElsewhere { decision, by } => (
            tone(*decision),
            glyph(*decision),
            strings::decided_elsewhere(*decision, by.as_deref()),
        ),
        _ => (Tone::Neutral, &glyphs::DASH, strings::TIMED_OUT.to_owned()),
    };
    let ink = if tone == Tone::Neutral {
        k.c.icon_muted
    } else {
        tone.colors(t).fg
    };
    row()
        .key("approval-outcome")
        .role("status")
        .label(words.clone())
        .w_full()
        .min_h(look::control_height(t, size))
        .gap(s.xs)
        .center_y()
        .child(icon(glyph, t.icons.sm).color(ink).a11y_hidden())
        .child(
            text(words)
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        )
}

const fn tone(decision: Decision) -> Tone {
    match decision {
        Decision::Denied => Tone::Danger,
        _ => Tone::Success,
    }
}

const fn glyph(decision: Decision) -> &'static systemprompt_ui_components::theme::rune::Icon {
    match decision {
        Decision::Denied => &glyphs::CIRCLE_X,
        _ => &glyphs::CHECK_SMALL,
    }
}
