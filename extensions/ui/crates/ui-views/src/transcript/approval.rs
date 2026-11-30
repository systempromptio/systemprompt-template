//! An approval request, drawn the same in the transcript under its tool call
//! and in the dock (one matched id, so it flies between them): who asked,
//! the title, what answering yes will do in one sentence, the exact subject
//! in mono (wrapped, never cut), the facts the answer rests on (the rule that
//! held the call, what Approve grants, when the request lapses), then Deny in
//! the danger tone and Approve as the one filled action, with their keys as
//! keycaps on a desktop. A request that can be widened offers Always allow,
//! which asks again naming the exact root before it grants it. An answer is
//! drawn in flight (the chosen button busy, the other disabled, both at their
//! size) until the server confirms it, rolls back to asking with the cause
//! when the server refuses it, and settles as decided, decided elsewhere or
//! timed out. A fact core does not carry yet is not drawn.

use systemprompt_engine::tools::PermissionRequest;
use systemprompt_ui_components::surface::{Elevation, Notch, Surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};

use super::approval_parts::{actions, facts, outcome, widen_confirm};
use super::strings;
use super::{Dispatch, TranscriptIntent};
use crate::look;
use systemprompt_ui_components::size_class::SizeClass;

/// How an answer was recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allowed,
    AllowedForSession,
    AllowedAlways,
    Denied,
}

/// Where an answer to a request stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ApprovalPhase {
    #[default]
    Asking,
    Approving,
    Denying,
    ConfirmingAlways,
    ApprovingAlways,
    Refused {
        cause: String,
    },
    Decided(Decision),
    DecidedElsewhere {
        decision: Decision,
        by: Option<String>,
    },
    TimedOut,
}

impl ApprovalPhase {
    #[must_use]
    pub const fn in_flight(&self) -> bool {
        matches!(self, Self::Approving | Self::Denying | Self::ApprovingAlways)
    }

    #[must_use]
    pub const fn is_settled(&self) -> bool {
        matches!(
            self,
            Self::Decided(_) | Self::DecidedElsewhere { .. } | Self::TimedOut
        )
    }
}

/// What the instance's approval view says about a request beyond the
/// gate's question: the agent that asked, the rule that held the call, and
/// how long until it lapses. The host fills what core carries (the phone
/// view's agent and expiry); a missing fact is not drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApprovalFacts {
    pub agent: Option<String>,
    pub rule: Option<String>,
    pub lapses_in_ms: Option<i64>,
}

/// A request from core awaiting the person's answer, keyed by its tool call.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingApproval {
    pub call: String,
    pub request: PermissionRequest,
    pub facts: ApprovalFacts,
    pub phase: ApprovalPhase,
}

impl PendingApproval {
    // Why: the root an Always answer widens to, as core's request names it.
    #[must_use]
    pub fn root(&self) -> Option<String> {
        (!self.request.always.is_empty()).then(|| self.request.always.join("\n"))
    }
}

pub const MATCH_PREFIX: &str = "approval/";

fn head(t: &Tokens, approval: &PendingApproval) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut el = row()
        .key("approval-head")
        .w_full()
        .gap(s.xs)
        .flex_wrap()
        .child(
            text(strings::APPROVAL)
                .key("approval-heading")
                .role("heading")
                .level(3)
                .font(k.ty.small_medium)
                .color(k.c.text_muted),
        );
    if let Some(agent) = &approval.facts.agent {
        el = el.child(
            text(strings::asked_by(agent))
                .key("approval-agent")
                .font(k.ty.small)
                .color(k.c.text_muted),
        );
    }
    el
}

fn subject(t: &Tokens, patterns: &[String]) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    text(patterns.join("\n"))
        .key("approval-patterns")
        .font(k.ty.mono)
        .color(k.c.text_base)
        .wrap()
        .w_full()
        .px(s.sm)
        .py(s.xs)
        .radius(k.radius.sm)
        .fill(look::quiet_fill(t))
}

fn status(t: &Tokens, phase: &ApprovalPhase) -> Option<El> {
    let words = match phase {
        ApprovalPhase::Denying => strings::DENYING,
        ApprovalPhase::Approving | ApprovalPhase::ApprovingAlways => strings::APPROVING,
        _ => return None,
    };
    Some(
        text(words)
            .key("approval-sending")
            .role("status")
            .font(t.kit.ty.small)
            .color(t.kit.c.text_muted)
            .live_region(LiveRegion::Polite),
    )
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
    let phase = &approval.phase;
    let request = &approval.request;
    let mut body = col()
        .key("approval-body")
        .w_full()
        .gap(s.xs)
        .child(head(t, approval))
        .child(
            text(request.title.trim().to_owned())
                .key("approval-title")
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .wrap()
                .w_full(),
        )
        .child(
            text(strings::will_happen(
                &request.permission,
                request.patterns.len() > 1,
            ))
            .key("approval-effect")
            .font(k.ty.ui)
            .color(k.c.text_base)
            .wrap()
            .w_full(),
        );
    if !request.patterns.is_empty() {
        body = body.child(subject(t, &request.patterns));
    }
    body = body.child(facts(t, approval));
    body = body.children(status(t, phase));
    if let ApprovalPhase::Refused { cause } = phase {
        body = body.child(look::inline_alert(
            t,
            "approval-refused",
            systemprompt_ui_components::feedback::Tone::Danger,
            &systemprompt_ui_components::theme::rune_kit::glyphs::CIRCLE_X,
            "",
            strings::explain(cause, strings::NEXT_APPROVAL),
        ));
    }
    let foot = match phase {
        ApprovalPhase::ConfirmingAlways | ApprovalPhase::ApprovingAlways => {
            widen_confirm(t, approval, size, send)
        },
        _ if phase.is_settled() => outcome(t, phase),
        _ => actions(t, approval, size, send),
    };
    let card = Surface::new(format!("approval-card-{call}"))
        .elevation(Elevation::Raised)
        .notch(Notch::Medium)
        .label(strings::APPROVAL)
        .child(body)
        .child(foot)
        .build(t)
        .w_full()
        .busy(phase.in_flight())
        .live_region(LiveRegion::Polite)
        .matched(format!("{MATCH_PREFIX}{call}"))
        .matched_motion(t.motion.dock_resolve);
    systemprompt_ui_components::motion::reflow(t, card)
}

// Why: the intents a card can send, so the parts module names them once.
pub(super) fn intent(make: fn(super::RowRef) -> TranscriptIntent, call: &str) -> TranscriptIntent {
    make(super::RowRef(call.to_owned()))
}
