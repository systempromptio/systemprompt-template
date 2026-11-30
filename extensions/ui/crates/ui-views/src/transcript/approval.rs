//! An approval request's card, as a phone and a Compact dock draw it (the
//! transcript keeps one quiet line once it is answered): who asked, the
//! title, what yes will do, the exact subject in mono, the facts the answer
//! rests on, then Deny in the danger tone and Approve filled, keys in their
//! tooltips. Always allow asks again naming the exact root. An answer is
//! drawn in flight until the server confirms it, returns to asking with the
//! cause when refused, and settles as decided, decided elsewhere, timed out
//! or no longer held. A phone card can carry a reason with Deny
//! ([`DenyFeedback`]). A fact core does not carry yet is not drawn.

use systemprompt_screens::tools::PermissionRequest;
use systemprompt_ui_components::surface::Surface;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::approval_facts::{facts, outcome, record};
use super::approval_frame::{CardFrame, DenyFeedback, feedback_field};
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
    NotFound,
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
            Self::Decided(_) | Self::DecidedElsewhere { .. } | Self::TimedOut | Self::NotFound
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

// Why: the in-flight line is drawn only while an answer is in flight; an
// idle card reserves no room for it, so the card is its content.
fn status(t: &Tokens, size: SizeClass, phase: &ApprovalPhase) -> Option<El> {
    let words = match phase {
        ApprovalPhase::Denying => strings::DENYING,
        ApprovalPhase::Approving | ApprovalPhase::ApprovingAlways => strings::APPROVING,
        ApprovalPhase::Queued(_) => strings::QUEUED_DECISION,
        _ => return None,
    };
    Some(
        text(words)
            .key("approval-sending")
            .role("status")
            .font(TextRole::Meta.style(t, size))
            .color(t.kit.c.text_muted)
            .live_region(LiveRegion::Polite),
    )
}

// Why: the transcript's own record of a request at Regular and Wide. While
// it waits it is answered in the dock floating over the conversation, so
// the transcript draws no second copy; once settled it is one quiet line.
// Compact keeps the card as it was.
pub fn approval_card<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    if size.is_compact() {
        approval_card_in(t, approval, size, send, CardFrame::default())
    } else if approval.phase == ApprovalPhase::Decided(ApprovalDecision::Denied) {
        // Why: the tool's own row already says it was denied and what to do
        // next; a second line would repeat it.
        col().key(format!("approval-record-{}", approval.call))
    } else if approval.phase.is_settled() {
        record(t, approval, size)
    } else {
        col().key(format!("approval-pending-{}", approval.call))
    }
}

pub fn approval_card_in<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    send: Dispatch<S>,
    frame: CardFrame,
) -> El {
    approval_card_with(t, approval, size, send, frame, None)
}

// Why: one card in the transcript and as a dock, so the dock IS the card's
// surface and a request reads the same wherever it is answered. A phone
// passes its reason draft as `feedback`; the desktop passes none.
pub fn approval_card_with<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    send: Dispatch<S>,
    frame: CardFrame,
    feedback: Option<DenyFeedback<'_, S>>,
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
    surface = surface.child(approval_body(
        t,
        approval,
        size,
        send,
        frame.widen,
        feedback,
    ));
    for el in frame.foot {
        surface = surface.child(el);
    }
    surface
        .build(t)
        .w_full()
        .busy(phase.in_flight())
        .live_region(LiveRegion::Polite)
}

fn approval_body<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    send: Dispatch<S>,
    widen: bool,
    feedback: Option<DenyFeedback<'_, S>>,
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
    body = body.children(feedback_field(t, size, phase, feedback));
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
        _ => actions(t, approval, size, widen, feedback.map(|f| f.edit), send),
    };
    col()
        .key("approval-content")
        .w_full()
        .gap(s.sm)
        .child(body)
        .child(foot)
}

// Why: the intents a card can send, so the parts module names them once.
pub(super) fn intent(make: fn(super::RowRef) -> TranscriptIntent, call: &str) -> TranscriptIntent {
    make(super::RowRef(call.to_owned()))
}
