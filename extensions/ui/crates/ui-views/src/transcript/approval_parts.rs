//! The actions of an approval card: one row on a desktop (Always allow
//! leading when the request can widen, Deny in the danger tone and Approve
//! filled trailing), stacked full width at Compact, and the
//! confirm step that names the exact root before an Always answer.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::approval::intent;
use super::approval_model::{ApprovalPhase, PendingApproval};
use super::bindings::{APPROVE_KEYS, DENY_KEYS};
use super::{Dispatch, RowRef, TranscriptIntent, strings};
use crate::composer::INPUT_KEY;
use crate::look::{self, DangerAction};
use systemprompt_ui_components::size_class::SizeClass;

// Why: each button has a fixed width, so a spinner or a disabled answer
// changes nothing beside it: three tall rows on a desktop, the card's
// width each on a phone.
const BUTTON_IN_ROWS: f32 = 3.0;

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

// Why: the reason lens, when the card has one, is read at the press, so
// Deny carries what was typed then; without one the press is the plain
// intent.
type Reason<S> = Option<fn(&mut S) -> &mut TextEdit>;

fn pressed<S: 'static>(
    make: fn(RowRef) -> TranscriptIntent,
    call: String,
    reason: Reason<S>,
) -> impl Fn(&mut S) -> TranscriptIntent + Clone + 'static {
    move |state: &mut S| match reason {
        Some(edit) => {
            let words = edit(state).text.trim().to_owned();
            let words = (!words.is_empty()).then_some(words);
            TranscriptIntent::DenyWithFeedback(RowRef(call.clone()), words)
        },
        None => intent(make, &call),
    }
}

fn slot<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    answer: Answer<'_>,
    danger: bool,
    reason: Reason<S>,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let height = look::control_height(t, size);
    let press = pressed(answer.make, answer.call.to_owned(), reason);
    let again = press.clone();
    let on_press = move |state: &mut S| {
        let intent = press(state);
        send(state, intent);
    };
    let live = !answer.busy && !answer.disabled;
    let tip_name = answer.label;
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
    // Why: an answered card leaves the conversation where it was, so focus
    // goes on to the composer rather than to whatever row is nearest.
    let button = if live {
        button.on_press_tx(move |state: &mut S, tx| {
            let intent = again(state);
            send(state, intent);
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        })
    } else {
        button
    };
    let slot = row()
        .key(format!("{}-slot", answer.key))
        .gap(s.xs)
        .center_y();
    if size.is_compact() {
        slot.w_full().child(button.w_full())
    } else {
        slot.child(look::tip(
            button.w(t.layout.row_tall * BUTTON_IN_ROWS),
            tip_name,
            Some(answer.keys),
        ))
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
    reason: Reason<S>,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let call = approval.call.as_str();
    let title = approval.request.title.trim();
    let phase = &approval.phase;
    let busy = phase.in_flight();
    let denying = matches!(phase, ApprovalPhase::Denying);
    let approving = matches!(phase, ApprovalPhase::Approving);
    // Why: an answer in flight is a disabled button that names it, with no
    // spinner: the session header's run dot is the view's one loop (N1).
    let deny = Answer {
        key: format!("deny-{call}"),
        label: if denying {
            strings::DENYING
        } else {
            strings::DENY
        },
        name: strings::deny_named(title),
        keys: DENY_KEYS,
        busy: false,
        disabled: busy,
        make: TranscriptIntent::Deny,
        call,
    };
    let approve = Answer {
        key: format!("approve-{call}"),
        label: if approving {
            strings::APPROVING
        } else {
            strings::APPROVE
        },
        name: strings::approve_named(title),
        keys: APPROVE_KEYS,
        busy: false,
        disabled: busy,
        make: TranscriptIntent::Approve,
        call,
    };
    let always =
        (widen && approval.root().is_some()).then(|| always_link(t, call, size, busy, send));
    let deny = slot(t, size, deny, true, reason, send);
    let approve = slot(t, size, approve, false, None, send);
    // Why: at Compact every action is a full-width row of its own, the
    // widest answer first; on a desktop the three share one row, Always
    // allow leading and the answers trailing.
    if size.is_compact() {
        let pair = col()
            .key("approval-actions")
            .w_full()
            .gap(s.xs)
            .child(deny)
            .child(approve);
        return col()
            .key("approval-foot")
            .w_full()
            .gap(s.xs)
            .children(always.map(El::w_full))
            .child(pair);
    }
    let pair = row()
        .key("approval-actions")
        .gap(s.sm)
        .center_y()
        .child(deny)
        .child(approve);
    row()
        .key("approval-foot")
        .w_full()
        .gap(s.sm)
        .center_y()
        .children(always)
        .child(row().grow(1.0))
        .child(pair)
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
        .disabled(busy)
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
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .wrap()
                .w_full(),
        )
        .child(
            text(root)
                .key("always-root")
                .font(TextRole::Mono.style(t, size))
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
