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
use systemprompt_ui_components::typography::TextRole;

use super::approval_facts::{facts, outcome};
use super::approval_parts::{actions, widen_confirm};
use super::{Dispatch, TranscriptIntent, strings};
use crate::look;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;

/// How an answer was recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecision {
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
    Queued(ApprovalDecision),
    Decided(ApprovalDecision),
    DecidedElsewhere {
        decision: ApprovalDecision,
        by: Option<String>,
    },
    TimedOut,
}

impl ApprovalPhase {
    #[must_use]
    pub const fn in_flight(&self) -> bool {
        matches!(
            self,
            Self::Approving | Self::Denying | Self::ApprovingAlways | Self::Queued(_)
        )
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
    pub decided_at_ms: Option<i64>,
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

// Why: the id a request's card carries, in the transcript or as a dock, so
// it flies between them.
#[must_use]
pub fn approval_match(call: &str) -> String {
    format!("{MATCH_PREFIX}{call}")
}

fn head(t: &Tokens, size: SizeClass, approval: &PendingApproval) -> El {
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
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted),
        );
    if let Some(agent) = &approval.facts.agent {
        el = el.child(
            text(strings::asked_by(agent))
                .key("approval-agent")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted),
        );
    }
    el
}

fn subject(t: &Tokens, size: SizeClass, patterns: &[String]) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    text(patterns.join("\n"))
        .key("approval-patterns")
        .font(TextRole::Mono.style(t, size))
        .color(k.c.text_base)
        .wrap()
        .w_full()
        .px(s.sm)
        .py(s.xs)
        .radius(k.radius.sm)
        .fill(look::quiet_fill(t))
}

// Why: the in-flight line keeps its line while the request is open, empty
// when nothing is in flight, so an answer sent or settled moves nothing.
fn status(t: &Tokens, size: SizeClass, phase: &ApprovalPhase) -> Option<El> {
    let words = match phase {
        ApprovalPhase::Denying => strings::DENYING,
        ApprovalPhase::Approving | ApprovalPhase::ApprovingAlways => strings::APPROVING,
        ApprovalPhase::Queued(_) => strings::QUEUED_DECISION,
        _ if phase.is_settled() => return None,
        _ => "",
    };
    Some(
        text(words)
            .key("approval-sending")
            .role("status")
            .font(TextRole::Meta.style(t, size))
            .color(t.kit.c.text_muted)
            .min_h(TextRole::Meta.style(t, size).line_height)
            .live_region(LiveRegion::Polite),
    )
}

/// Where a card is drawn: its surface's elevation and notch, the lines a
/// dock adds above and below the request, and whether the card offers
/// Always allow itself (a dock offers its own).
pub struct CardFrame {
    pub elevation: Elevation,
    pub notch: Notch,
    pub top: Vec<El>,
    pub foot: Vec<El>,
    pub widen: bool,
}

impl Default for CardFrame {
    fn default() -> Self {
        Self {
            elevation: Elevation::Raised,
            notch: Notch::Medium,
            top: Vec::new(),
            foot: Vec::new(),
            widen: true,
        }
    }
}

pub fn approval_card<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    approval_card_in(t, approval, size, send, CardFrame::default())
}

// Why: one card in the transcript and as a dock, so the dock IS the card's
// surface and a flight between them carries one surface of one structure.
pub fn approval_card_in<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    send: Dispatch<S>,
    frame: CardFrame,
) -> El {
    let call = approval.call.clone();
    let phase = &approval.phase;
    let mut surface = Surface::new(format!("approval-card-{call}"))
        .elevation(frame.elevation)
        .notch(frame.notch)
        .label(strings::APPROVAL);
    for el in frame.top {
        surface = surface.child(el);
    }
    surface = surface.child(approval_body(t, approval, size, send, frame.widen));
    for el in frame.foot {
        surface = surface.child(el);
    }
    let card = surface
        .build(t)
        .w_full()
        .busy(phase.in_flight())
        .live_region(LiveRegion::Polite);
    systemprompt_ui_components::motion::reflow(t, card)
}

fn approval_body<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    send: Dispatch<S>,
    widen: bool,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let phase = &approval.phase;
    let request = &approval.request;
    let mut body = col()
        .key("approval-body")
        .w_full()
        .gap(s.xs)
        .child(head(t, size, approval))
        .child(
            text(request.title.trim().to_owned())
                .key("approval-title")
                .font(TextRole::ItemTitle.style(t, size))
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
            .font(TextRole::Body.style(t, size))
            .color(k.c.text_base)
            .wrap()
            .w_full(),
        );
    if !request.patterns.is_empty() {
        body = body.child(subject(t, size, &request.patterns));
    }
    body = body.child(facts(t, size, approval));
    body = body.children(status(t, size, phase));
    if let ApprovalPhase::Refused { cause } = phase {
        body = body.child(
            InlineNotice::new(
                "approval-refused",
                strings::explain(cause, strings::NEXT_APPROVAL),
            )
            .size_class(size)
            .build(t),
        );
    }
    let foot = match phase {
        ApprovalPhase::ConfirmingAlways | ApprovalPhase::ApprovingAlways => {
            widen_confirm(t, approval, size, send)
        },
        _ if phase.is_settled() => outcome(t, phase, size),
        _ => actions(t, approval, size, widen, send),
    };
    // Why: the request itself carries the matched id, one structure in the
    // transcript and in the dock, so it flies between surfaces of different
    // sizes without being scaled with them.
    col()
        .key("approval-content")
        .matched(approval_match(&approval.call))
        .matched_motion(t.motion.dock_resolve)
        .w_full()
        .gap(s.sm)
        .child(body)
        .child(foot)
}

// Why: the intents a card can send, so the parts module names them once.
pub(super) fn intent(make: fn(super::RowRef) -> TranscriptIntent, call: &str) -> TranscriptIntent {
    make(super::RowRef(call.to_owned()))
}
