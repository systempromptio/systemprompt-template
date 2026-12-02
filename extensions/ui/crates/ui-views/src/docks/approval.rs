//! A permission request in the composer's place. The body is the
//! transcript's facts (what asks, the patterns, the rule, a refusal's
//! cause); the dock adds only the stage the person is in and the actions.
//! Asking offers Allow once (the primary), Always allow, Deny and Deny with
//! reason. Always allow is a stage: it previews the rule it would add and
//! waits for Confirm. Deny with reason is a stage too: a field for the
//! reason, with Deny as the primary and Back. An answer in flight holds the
//! buttons, with the pressed one busy.

use systemprompt_ui_components::dock_frame::{FrameAction, FrameActionKind};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, LiveRegion, Tx, col, text};
use systemprompt_ui_components::typography::{self, TextRole};

use super::bindings::{ALWAYS_KEYS, APPROVE_KEYS, DENY_KEYS, REASON_KEYS};
use super::frame::{Held, act, hint};
use super::{DockHost, DockIntent, strings};
use crate::look;
use crate::transcript::{ApprovalPhase, PendingApproval, RowRef, approval_facts_body};

fn row_of(a: &PendingApproval) -> RowRef {
    RowRef(a.call.clone())
}

fn mono(t: &Tokens, size: SizeClass, key: &str, words: String) -> El {
    let s = &t.layout.space;
    text(words)
        .key(key.to_owned())
        .font(TextRole::Mono.style(t, size))
        .color(t.kit.c.text_base)
        .wrap()
        .w_full()
        .px(s.sm)
        .py(s.xs)
        .radius(t.kit.radius.sm)
        .fill(look::quiet_fill(t))
}

// Why: Always allow names the exact rule it adds before it adds it.
fn preview(t: &Tokens, size: SizeClass, a: &PendingApproval) -> El {
    col()
        .key("always-confirm")
        .role("group")
        .label(strings::ALLOW_ALWAYS)
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            typography::body(t, size, strings::widens(&a.request.permission))
                .key("always-question")
                .wrap()
                .w_full(),
        )
        .child(mono(t, size, "always-root", a.root().unwrap_or_default()))
}

// Why: a focused field keeps its keys from the dock's region, so the field
// answers both itself: Enter sends the deny with the reason, Escape backs
// out of the stage. A held Enter never decides.
fn reason<S: 'static>(t: &Tokens, a: &PendingApproval, host: DockHost<S>) -> El {
    let (lens, send) = (host.state, host.send);
    let (edit_call, key_call, submit_call) = (a.call.clone(), a.call.clone(), a.call.clone());
    TextFieldProps::new(format!("dock-reason-{}", a.call), strings::REASON)
        .labelless()
        .autofocus()
        .placeholder(strings::REASON_PLACEHOLDER)
        .disabled(a.phase.in_flight())
        .view_with(
            t,
            &a.reason,
            move |state: &mut S| lens(state).text_mut(&edit_call),
            move |input| {
                input
                    .on_key(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                        let row = RowRef(key_call.clone());
                        match ev.key {
                            Key::Escape => send(state, DockIntent::CancelReason(row)),
                            Key::Enter if tx.key_repeat() => {},
                            Key::Enter => {
                                let feedback = lens(state)
                                    .approval(&key_call)
                                    .and_then(PendingApproval::feedback);
                                send(state, DockIntent::Deny { row, feedback });
                            },
                            _ => return false,
                        }
                        true
                    })
                    // Why: a single-line field takes Return as its submit, so the
                    // key handler never sees it; the submit sends the denial.
                    .on_submit(move |state: &mut S, tx: &mut Tx| {
                        if tx.key_repeat() {
                            return;
                        }
                        let feedback = lens(state)
                            .approval(&submit_call)
                            .and_then(PendingApproval::feedback);
                        let row = RowRef(submit_call.clone());
                        send(state, DockIntent::Deny { row, feedback });
                    })
            },
        )
}

fn status(t: &Tokens, size: SizeClass, phase: &ApprovalPhase) -> Option<El> {
    let words = match phase {
        ApprovalPhase::Queued(_) => strings::QUEUED,
        ApprovalPhase::Approving
        | ApprovalPhase::Denying { .. }
        | ApprovalPhase::ApprovingAlways => strings::SENDING,
        _ => return None,
    };
    Some(
        typography::meta(t, size, words)
            .key("approval-sending")
            .role("status")
            .live_region(LiveRegion::Polite),
    )
}

fn asking<S: 'static>(a: &PendingApproval, host: DockHost<S>, held: &mut Held) {
    let row = row_of(a);
    let title = a.request.title.trim();
    let busy = a.phase.in_flight();
    let call = &a.call;
    held.actions.push(
        act(
            format!("approve-{call}"),
            strings::ALLOW_ONCE,
            FrameActionKind::Primary,
            host,
            DockIntent::Approve(row.clone()),
        )
        .name(strings::allow_named(title))
        .keys(APPROVE_KEYS)
        .busy(a.phase == ApprovalPhase::Approving)
        .disabled(busy),
    );
    if a.root().is_some() {
        held.actions.push(
            act(
                format!("approval-always-{call}"),
                strings::ALLOW_ALWAYS,
                FrameActionKind::Secondary,
                host,
                DockIntent::Widen(row.clone()),
            )
            .keys(ALWAYS_KEYS)
            .disabled(busy),
        );
        held.hints.push(hint(ALWAYS_KEYS, strings::ALLOW_ALWAYS));
    }
    held.actions.push(
        act(
            format!("deny-{call}"),
            strings::DENY,
            FrameActionKind::Quiet,
            host,
            DockIntent::deny(row.clone()),
        )
        .name(strings::deny_named(title))
        .keys(DENY_KEYS)
        .busy(matches!(a.phase, ApprovalPhase::Denying { .. }))
        .disabled(busy),
    );
    held.actions.push(
        act(
            format!("deny-reason-{call}"),
            strings::DENY_WITH_REASON,
            FrameActionKind::Quiet,
            host,
            DockIntent::OpenReason(row),
        )
        .keys(REASON_KEYS)
        .disabled(busy),
    );
    held.hints
        .insert(0, hint(APPROVE_KEYS, strings::ALLOW_ONCE));
    held.hints.push(hint(DENY_KEYS, strings::DENY));
    held.hints
        .push(hint(REASON_KEYS, strings::DENY_WITH_REASON));
}

fn widening<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    a: &PendingApproval,
    host: DockHost<S>,
    held: &mut Held,
) {
    let row = row_of(a);
    let busy = a.phase == ApprovalPhase::ApprovingAlways;
    let root = a.root().unwrap_or_default();
    held.body.push(preview(t, size, a));
    held.actions.push(
        act(
            format!("approve-always-{}", a.call),
            strings::CONFIRM_ALWAYS,
            FrameActionKind::Primary,
            host,
            DockIntent::ConfirmWiden(row.clone()),
        )
        .name(strings::always_named(&root))
        .keys(APPROVE_KEYS)
        .busy(busy),
    );
    held.actions.push(
        act(
            format!("cancel-always-{}", a.call),
            strings::CANCEL,
            FrameActionKind::Quiet,
            host,
            DockIntent::CancelWiden(row),
        )
        .keys("Escape")
        .disabled(busy),
    );
    held.hints.push(hint(APPROVE_KEYS, strings::CONFIRM_ALWAYS));
    held.hints.push(hint("Escape", strings::CANCEL));
}

// Why: the primary reads the typed reason as it is pressed, so the intent
// itself carries it to the host.
fn giving_reason<S: 'static>(t: &Tokens, a: &PendingApproval, host: DockHost<S>, held: &mut Held) {
    let (lens, send) = (host.state, host.send);
    let call = a.call.clone();
    held.uncapped = true;
    held.body.push(reason(t, a, host));
    held.actions.push(
        FrameAction::new(format!("deny-{call}"), strings::DENY)
            .kind(FrameActionKind::Primary)
            .name(strings::deny_named(a.request.title.trim()))
            .keys(APPROVE_KEYS)
            .on_press(move |state: &mut S| {
                let feedback = lens(state)
                    .approval(&call)
                    .and_then(PendingApproval::feedback);
                send(
                    state,
                    DockIntent::Deny {
                        row: RowRef(call.clone()),
                        feedback,
                    },
                );
            }),
    );
    held.actions.push(
        act(
            format!("reason-back-{}", a.call),
            strings::BACK,
            FrameActionKind::Quiet,
            host,
            DockIntent::CancelReason(row_of(a)),
        )
        .keys("Escape"),
    );
    held.hints.push(hint(APPROVE_KEYS, strings::DENY));
    held.hints.push(hint("Escape", strings::BACK));
}

pub(super) fn held<S: 'static>(
    t: &Tokens,
    a: &PendingApproval,
    offline: bool,
    size: SizeClass,
    host: DockHost<S>,
) -> Held {
    let mut held = Held::new(strings::PERMISSION_TITLE);
    held.busy = a.phase.in_flight();
    // Why: giving a reason, the request's facts already stand in the
    // transcript row above, so the field alone fills the body and sits in
    // view (the facts pushed it below the cap, out of the window).
    if a.phase != ApprovalPhase::GivingReason {
        held.body.push(approval_facts_body(t, a, size));
    }
    match &a.phase {
        ApprovalPhase::Widening | ApprovalPhase::ApprovingAlways => {
            widening(t, size, a, host, &mut held);
        },
        ApprovalPhase::GivingReason => giving_reason(t, a, host, &mut held),
        _ => asking(a, host, &mut held),
    }
    held.body.extend(status(t, size, &a.phase));
    if matches!(a.phase, ApprovalPhase::Refused { .. }) {
        held.body
            .push(typography::meta(t, size, strings::NEXT_APPROVAL).key("approval-next"));
    }
    if offline {
        held.body.push(
            InlineNotice::new("dock-offline", strings::OFFLINE)
                .size_class(size)
                .build(t),
        );
    }
    held
}
