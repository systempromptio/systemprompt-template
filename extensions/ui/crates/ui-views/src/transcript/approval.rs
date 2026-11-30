//! An approval request: its title, what answering yes will do in one
//! sentence, the exact subject in mono, then Deny and Approve with their keys
//! as keycaps on a desktop. The same card sits in the transcript under its
//! tool call and in the dock, and carries one matched id so it flies between
//! them. An answer is drawn in flight (the chosen button busy, both at their
//! size) until the server confirms it, and rolls back to asking, with the
//! cause and the next step, when the server refuses it. Core's request names
//! no rule, so the card shows none.

use systemprompt_engine::tools::PermissionRequest;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::surface::{Elevation, Notch, Surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};

use super::bindings::{APPROVE_KEYS, DENY_KEYS};
use super::{Dispatch, RowRef, TranscriptIntent, strings};
use crate::look;
use systemprompt_ui_components::size_class::SizeClass;

/// Where an answer to a request stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ApprovalPhase {
    #[default]
    Asking,
    Approving,
    Denying,
    Refused {
        cause: String,
    },
}

impl ApprovalPhase {
    #[must_use]
    pub const fn in_flight(&self) -> bool {
        matches!(self, Self::Approving | Self::Denying)
    }
}

/// A request from core awaiting the person's answer, keyed by its tool call.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingApproval {
    pub call: String,
    pub request: PermissionRequest,
    pub phase: ApprovalPhase,
}

pub const MATCH_PREFIX: &str = "approval/";

// Why: each button has a fixed width, so a spinner or a disabled answer
// changes nothing beside it: three tall rows on a desktop, half the card
// each on a phone.
const BUTTON_IN_ROWS: f32 = 3.0;

fn actions<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let call = approval.call.clone();
    let title = approval.request.title.trim();
    let phase = &approval.phase;
    let busy = phase.in_flight();
    let height = look::control_height(t, size);
    let answer = |key: String,
                  label: &'static str,
                  name: String,
                  kind: ButtonKind,
                  spinning: bool,
                  keys: &'static str,
                  intent: fn(RowRef) -> TranscriptIntent| {
        let target = RowRef(call.clone());
        let button = ButtonProps::new(key.clone(), label)
            .kind(kind)
            .busy(spinning)
            .disabled(busy && !spinning)
            .view(t, move |state: &mut S| send(state, intent(target.clone())))
            .min_h(height)
            .label(name);
        let slot = row().key(format!("{key}-slot")).gap(s.xs).center_y();
        if size.is_compact() {
            slot.grow(1.0).child(button.w_full())
        } else {
            slot.child(look::keycaps(t, format!("{key}-keys"), keys))
                .child(button.w(t.layout.row_tall * BUTTON_IN_ROWS))
        }
    };
    row()
        .key("approval-actions")
        .w_full()
        .gap(s.sm)
        .justify_end()
        .child(answer(
            format!("deny-{call}"),
            strings::DENY,
            strings::deny_named(title),
            ButtonKind::Secondary,
            matches!(phase, ApprovalPhase::Denying),
            DENY_KEYS,
            TranscriptIntent::Deny,
        ))
        .child(answer(
            format!("approve-{call}"),
            strings::APPROVE,
            strings::approve_named(title),
            ButtonKind::Primary,
            matches!(phase, ApprovalPhase::Approving),
            APPROVE_KEYS,
            TranscriptIntent::Approve,
        ))
}

pub fn approval_card<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let call = approval.call.clone();
    let title = approval.request.title.trim();
    let phase = &approval.phase;
    let busy = phase.in_flight();
    let mut body = col()
        .key("approval-body")
        .w_full()
        .gap(s.xs)
        .child(
            text(strings::APPROVAL)
                .key("approval-heading")
                .role("heading")
                .level(3)
                .font(k.ty.small_medium)
                .color(k.c.text_muted),
        )
        .child(
            text(title.to_owned())
                .key("approval-title")
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .wrap()
                .w_full(),
        )
        .child(
            text(strings::will_happen(
                &approval.request.permission,
                approval.request.patterns.len() > 1,
            ))
            .key("approval-effect")
            .font(k.ty.ui)
            .color(k.c.text_base)
            .wrap()
            .w_full(),
        );
    if !approval.request.patterns.is_empty() {
        body = body.child(
            text(approval.request.patterns.join("\n"))
                .key("approval-patterns")
                .font(k.ty.mono)
                .color(k.c.text_base)
                .wrap()
                .w_full()
                .px(s.sm)
                .py(s.xs)
                .radius(k.radius.sm)
                .fill(look::quiet_fill(t)),
        );
    }
    if busy {
        let words = if matches!(phase, ApprovalPhase::Denying) {
            strings::DENYING
        } else {
            strings::APPROVING
        };
        body = body.child(
            text(words)
                .key("approval-sending")
                .role("status")
                .font(k.ty.small)
                .color(k.c.text_muted)
                .live_region(LiveRegion::Polite),
        );
    }
    if let ApprovalPhase::Refused { cause } = phase {
        body = body.child(
            Banner::new(
                "approval-refused",
                Tone::Danger,
                strings::explain(cause, strings::NEXT_APPROVAL),
            )
            .build(t)
            .live_region(LiveRegion::Assertive),
        );
    }
    let actions = actions(t, approval, size, send);
    let card = Surface::new(format!("approval-card-{call}"))
        .elevation(Elevation::Raised)
        .notch(Notch::Medium)
        .label(strings::APPROVAL)
        .child(body)
        .child(actions)
        .build(t)
        .w_full()
        .busy(busy)
        .live_region(LiveRegion::Polite)
        .matched(format!("{MATCH_PREFIX}{call}"))
        .matched_motion(t.motion.dock_resolve);
    systemprompt_ui_components::motion::reflow(t, card)
}
