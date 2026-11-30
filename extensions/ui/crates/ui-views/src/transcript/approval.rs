//! An approval request: what a tool asks to do, and Approve and Deny. The
//! same card sits in the transcript under its tool call and in the dock, and
//! carries one matched id so it flies between them. An answer is drawn in
//! flight until the server confirms it, and rolls back to asking, with the
//! cause, when the server refuses it.

use systemprompt_engine::tools::PermissionRequest;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::surface::{Elevation, Notch, Surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};

use super::{Dispatch, RowRef, TranscriptIntent, strings};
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
    let mut body = col().key("approval-body").w_full().gap(s.xs).child(
        text(strings::APPROVAL)
            .key("approval-heading")
            .role("heading")
            .level(3)
            .font(k.ty.small_medium)
            .color(k.c.text_muted),
    );
    body = body.child(
        text(title.to_owned())
            .key("approval-title")
            .font(k.ty.body_medium)
            .color(k.c.text_base)
            .wrap()
            .w_full(),
    );
    if !approval.request.patterns.is_empty() {
        body = body.child(
            text(approval.request.patterns.join("\n"))
                .key("approval-patterns")
                .font(k.ty.mono)
                .color(k.c.text_muted)
                .wrap()
                .w_full()
                .px(s.sm)
                .py(s.xs)
                .radius(k.radius.sm)
                .fill(k.c.layer_02),
        );
    }
    if busy {
        let words = if matches!(phase, ApprovalPhase::Denying) {
            strings::DENYING
        } else {
            strings::APPROVING
        };
        body = body.child(systemprompt_ui_components::motion::reflow(
            t,
            text(words)
                .key("approval-sending")
                .role("status")
                .font(k.ty.small)
                .color(k.c.text_muted)
                .live_region(LiveRegion::Polite),
        ));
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
    let hit = size.hit_target(t);
    // Why: the buttons keep their words and width while an answer is in
    // flight, so nothing beside them moves; the status line says it.
    let button = |key: String, label, kind, intent: fn(RowRef) -> TranscriptIntent| {
        let target = RowRef(call.clone());
        let el = ButtonProps::new(key, label)
            .kind(kind)
            .disabled(busy)
            .view(t, move |state: &mut S| send(state, intent(target.clone())))
            .min_h(hit);
        if size.is_compact() { el.grow(1.0) } else { el }
    };
    let actions = row()
        .key("approval-actions")
        .w_full()
        .gap(s.sm)
        .justify_end()
        .child(
            button(
                format!("deny-{call}"),
                strings::DENY,
                ButtonKind::Secondary,
                TranscriptIntent::Deny,
            )
            .label(strings::deny_named(title)),
        )
        .child(
            button(
                format!("approve-{call}"),
                strings::APPROVE,
                ButtonKind::Primary,
                TranscriptIntent::Approve,
            )
            .label(strings::approve_named(title)),
        );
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
        .matched_motion(t.motion.morph);
    systemprompt_ui_components::motion::reflow(t, card)
}
