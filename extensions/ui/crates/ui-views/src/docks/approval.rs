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
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, text};
use systemprompt_ui_components::typography::{self, TextRole};

use super::bindings::{ALWAYS_KEYS, APPROVE_KEYS, DENY_KEYS, REASON_KEYS};
use super::frame::{Held, act, hint};
use super::reason::reason;
use super::strings::DockWords as W;
use super::{DockHost, DockIntent};
use systemprompt_ui_components::locale::{Catalogue, Locale};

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
fn preview(t: &Tokens, (l, size): (Locale, SizeClass), a: &PendingApproval) -> El {
    col()
        .key("always-confirm")
        .role("group")
        .label(W::AllowAlways.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            typography::body(
                t,
                size,
                W::Widens.say(l, &[("permission", &a.request.permission)]),
            )
            .key("always-question")
            .wrap()
            .w_full(),
        )
        .child(mono(t, size, "always-root", a.root().unwrap_or_default()))
}

fn status(t: &Tokens, (l, size): (Locale, SizeClass), phase: &ApprovalPhase) -> Option<El> {
    let words = match phase {
        ApprovalPhase::Queued(_) => W::Queued.text(l),
        ApprovalPhase::Approving
        | ApprovalPhase::Denying { .. }
        | ApprovalPhase::ApprovingAlways => W::Sending.text(l),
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
    let l = held.locale;
    let row = row_of(a);
    let title = a.request.title.trim();
    let busy = a.phase.in_flight();
    let call = &a.call;
    held.actions.push(
        act(
            format!("approve-{call}"),
            W::AllowOnce.text(l),
            FrameActionKind::Primary,
            host,
            DockIntent::Approve(row.clone()),
        )
        .name(W::AllowNamed.say(l, &[("title", title)]))
        .keys(APPROVE_KEYS)
        .busy(a.phase == ApprovalPhase::Approving)
        .disabled(busy),
    );
    if a.root().is_some() {
        held.actions.push(
            act(
                format!("approval-always-{call}"),
                W::AllowAlways.text(l),
                FrameActionKind::Secondary,
                host,
                DockIntent::Widen(row.clone()),
            )
            .keys(ALWAYS_KEYS)
            .disabled(busy),
        );
        held.hints.push(hint(ALWAYS_KEYS, W::AllowAlways.text(l)));
    }
    held.actions.push(
        act(
            format!("deny-{call}"),
            W::Deny.text(l),
            FrameActionKind::Quiet,
            host,
            DockIntent::deny(row.clone()),
        )
        .name(W::DenyNamed.say(l, &[("title", title)]))
        .keys(DENY_KEYS)
        .busy(matches!(a.phase, ApprovalPhase::Denying { .. }))
        .disabled(busy),
    );
    held.actions.push(
        act(
            format!("deny-reason-{call}"),
            W::DenyWithReason.text(l),
            FrameActionKind::Quiet,
            host,
            DockIntent::OpenReason(row),
        )
        .keys(REASON_KEYS)
        .disabled(busy),
    );
    held.hints
        .insert(0, hint(APPROVE_KEYS, W::AllowOnce.text(l)));
    held.hints.push(hint(DENY_KEYS, W::Deny.text(l)));
    held.hints
        .push(hint(REASON_KEYS, W::DenyWithReason.text(l)));
}

fn widening<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    a: &PendingApproval,
    host: DockHost<S>,
    held: &mut Held,
) {
    let l = held.locale;
    let row = row_of(a);
    let busy = a.phase == ApprovalPhase::ApprovingAlways;
    let root = a.root().unwrap_or_default();
    held.body.push(preview(t, (l, size), a));
    held.actions.push(
        act(
            format!("approve-always-{}", a.call),
            W::ConfirmAlways.text(l),
            FrameActionKind::Primary,
            host,
            DockIntent::ConfirmWiden(row.clone()),
        )
        .name(W::AlwaysNamed.say(l, &[("root", &root)]))
        .keys(APPROVE_KEYS)
        .busy(busy),
    );
    held.actions.push(
        act(
            format!("cancel-always-{}", a.call),
            W::Cancel.text(l),
            FrameActionKind::Quiet,
            host,
            DockIntent::CancelWiden(row),
        )
        .keys("Escape")
        .disabled(busy),
    );
    held.hints
        .push(hint(APPROVE_KEYS, W::ConfirmAlways.text(l)));
    held.hints.push(hint("Escape", W::Cancel.text(l)));
}

// Why: the primary reads the typed reason as it is pressed, so the intent
// itself carries it to the host.
fn giving_reason<S: 'static>(t: &Tokens, a: &PendingApproval, host: DockHost<S>, held: &mut Held) {
    let (lens, send) = (host.state, host.send);
    let l = held.locale;
    let call = a.call.clone();
    held.uncapped = true;
    held.body.push(reason(t, l, a, host));
    held.actions.push(
        FrameAction::new(format!("deny-{call}"), W::Deny.text(l))
            .kind(FrameActionKind::Primary)
            .name(W::DenyNamed.say(l, &[("title", a.request.title.trim())]))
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
            W::Back.text(l),
            FrameActionKind::Quiet,
            host,
            DockIntent::CancelReason(row_of(a)),
        )
        .keys("Escape"),
    );
    held.hints.push(hint(APPROVE_KEYS, W::Deny.text(l)));
    held.hints.push(hint("Escape", W::Back.text(l)));
}

pub(super) fn held<S: 'static>(
    (t, l): (&Tokens, Locale),
    a: &PendingApproval,
    offline: bool,
    size: SizeClass,
    host: DockHost<S>,
) -> Held {
    let mut held = Held::new(l, W::PermissionTitle.text(l));
    held.busy = a.phase.in_flight();
    // Why: giving a reason, the request's facts already stand in the
    // transcript row above, so the field alone fills the body and sits in
    // view (the facts pushed it below the cap, out of the window).
    if a.phase != ApprovalPhase::GivingReason {
        held.body.push(approval_facts_body(t, l, a, size));
    }
    match &a.phase {
        ApprovalPhase::Widening | ApprovalPhase::ApprovingAlways => {
            widening(t, size, a, host, &mut held);
        },
        ApprovalPhase::GivingReason => giving_reason(t, a, host, &mut held),
        _ => asking(a, host, &mut held),
    }
    held.body.extend(status(t, (l, size), &a.phase));
    if matches!(a.phase, ApprovalPhase::Refused { .. }) {
        held.body
            .push(typography::meta(t, size, W::NextApproval.text(l)).key("approval-next"));
    }
    if offline {
        held.body.push(
            InlineNotice::new("dock-offline", W::Offline.text(l))
                .size_class(size)
                .build(t),
        );
    }
    held
}
