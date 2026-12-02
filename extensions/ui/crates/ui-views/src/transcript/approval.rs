//! An approval request's facts, as the dock draws them in the composer's
//! place and a settled request's body: who asked, the title, what yes will
//! do, the exact subject in mono and the facts the answer rests on. The
//! dock builds every action itself; nothing here answers a request. A fact
//! core does not carry yet is not drawn.

use systemprompt_screens::tools::PermissionRequest;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::approval_facts::facts;
use super::approval_model::{ApprovalPhase, ApprovalRecord, PendingApproval};
use super::approval_record::outcome;
use super::strings::{self, TranscriptWords as W, explain};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::look;

fn head(t: &Tokens, (l, size): (Locale, SizeClass), agent: Option<&str>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut el = row()
        .key("approval-head")
        .w_full()
        .gap(s.xs)
        .flex_wrap()
        .child(
            text(W::Approval.text(l))
                .key("approval-heading")
                .role("heading")
                .level(3)
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted),
        );
    if let Some(agent) = agent {
        el = el.child(
            text(W::AskedBy.say(l, &[("agent", agent)]))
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

// Why: the lines a request reads as wherever it is drawn, pending or
// settled: the head, the title, what yes will do and the exact subject.
fn request_lines(
    t: &Tokens,
    (l, size): (Locale, SizeClass),
    agent: Option<&str>,
    request: &PermissionRequest,
) -> El {
    let k = &t.kit;
    let mut body = col()
        .key("approval-body")
        .w_full()
        .gap(t.layout.space.xs)
        .child(head(t, (l, size), agent))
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
                l,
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
    body
}

// Why: the facts of a pending request and nothing to press: the dock frames
// it and owns every answer, stage and key. A refused answer's cause is a
// fact of the request until it is answered again.
pub fn approval_facts_body(
    t: &Tokens,
    l: Locale,
    approval: &PendingApproval,
    size: SizeClass,
) -> El {
    let mut body = request_lines(
        t,
        (l, size),
        approval.facts.agent.as_deref(),
        &approval.request,
    )
    .child(facts(t, (l, size), &approval.facts, false));
    if let ApprovalPhase::Refused { cause } = &approval.phase {
        body = body.child(
            InlineNotice::new("approval-refused", explain(cause, W::NextApproval.text(l)))
                .size_class(size)
                .build(t),
        );
    }
    body
}

// Why: a settled request read on a page of its own (a phone's request
// page): the same lines, when it was decided, and the outcome where the
// answers stood, so a request that lands decided keeps its size.
pub fn approval_record_body(t: &Tokens, l: Locale, record: &ApprovalRecord, size: SizeClass) -> El {
    let lines = request_lines(t, (l, size), record.facts.agent.as_deref(), &record.request)
        .child(facts(t, (l, size), &record.facts, true));
    col()
        .key("approval-content")
        .w_full()
        .gap(t.layout.space.sm)
        .child(lines)
        .child(outcome(t, l, &record.outcome, size))
}
