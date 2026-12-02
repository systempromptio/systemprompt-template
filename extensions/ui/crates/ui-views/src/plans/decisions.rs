//! The Decisions and Activity sections: decisions still to answer, each
//! with whom it is for, the phase it holds and Answer, then those answered
//! and taken with their answer; and the plan's activity, newest first.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::look::{press, status_word};
use super::words::PlanWords as W;
use super::{PlanActivityLine, PlanDecision, PlanDecisionStatus, PlanEvent, PlansPanelIntent};
use crate::governance::{ago_in, muted_line};

type Send<S> = fn(&mut S, PlansPanelIntent);

const fn decision_word(status: PlanDecisionStatus) -> W {
    match status {
        PlanDecisionStatus::Pending => W::DecisionPending,
        PlanDecisionStatus::Answered => W::DecisionAnswered,
        PlanDecisionStatus::Decided => W::DecisionDecided,
        PlanDecisionStatus::Validated => W::DecisionValidated,
        PlanDecisionStatus::Superseded => W::DecisionSuperseded,
    }
}

fn decision<S: 'static>(
    t: &Tokens,
    item: &PlanDecision,
    (size, l): (SizeClass, Locale),
    (busy, send): (bool, Send<S>),
) -> El {
    let id = item.id.as_str();
    let mut facts = vec![decision_word(item.status).text(l).to_owned()];
    if let Some(to) = &item.to {
        facts.push(W::DockTo.say(l, &[("name", to.as_str())]));
    }
    if let Some(phase) = &item.blocks {
        facts.push(W::DecisionBlocks.say(l, &[("phase", phase.as_str())]));
    }
    let facts = facts.join(", ");
    let mut card = col()
        .key(format!("plan-decision-{id}"))
        .role("listitem")
        .label(format!("{}, {facts}", item.question))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(
            typography::body_strong(t, size, item.question.clone())
                .key(format!("plan-decision-{id}-question"))
                .wrap(),
        )
        .child(
            typography::meta(t, size, facts)
                .key(format!("plan-decision-{id}-facts"))
                .wrap(),
        );
    if let Some(answer) = &item.answer {
        let said = W::DecisionAnswer.say(l, &[("answer", answer.as_str())]);
        card = card.child(
            typography::body(t, size, said)
                .key(format!("plan-decision-{id}-answer"))
                .wrap(),
        );
    }
    if item.status == PlanDecisionStatus::Pending {
        card = card.child(press(
            t,
            (
                &format!("plan-decision-{id}-answer-open"),
                W::Answer.text(l),
                ButtonKind::Secondary,
            ),
            (busy, false),
            size,
            (send, PlansPanelIntent::Answer(item.id.clone())),
        ));
    }
    card
}

pub(super) fn decisions<S: 'static>(
    t: &Tokens,
    list: &[PlanDecision],
    (size, l): (SizeClass, Locale),
    (busy, send): (bool, Send<S>),
) -> El {
    let s = &t.layout.space;
    let mut part = col().key("plan-decisions").w_full().gap(s.md);
    if list.is_empty() {
        return part.child(muted_line(
            t,
            "plan-decisions-empty",
            W::DecisionsEmpty.text(l),
            size,
        ));
    }
    let (pending, rest): (Vec<&PlanDecision>, Vec<&PlanDecision>) = list
        .iter()
        .partition(|d| d.status == PlanDecisionStatus::Pending);
    for (key, word, group) in [
        ("plan-decisions-pending", W::DecisionsPending, pending),
        ("plan-decisions-rest", W::DecisionsRest, rest),
    ] {
        if group.is_empty() {
            continue;
        }
        part = part.child(
            col()
                .key(key)
                .role("list")
                .label(word.text(l))
                .w_full()
                .gap(s.sm)
                .child(typography::meta(t, size, word.text(l)).key(format!("{key}-title")))
                .children(
                    group
                        .into_iter()
                        .map(|d| decision(t, d, (size, l), (busy, send))),
                ),
        );
    }
    part
}

fn event_words(event: &PlanEvent, l: Locale) -> String {
    match event {
        PlanEvent::Step { number, status } => W::ActivityStep.say(
            l,
            &[
                ("phase", number.as_str()),
                ("status", status_word(*status).text(l)),
            ],
        ),
        PlanEvent::Asked { question } => {
            W::ActivityAsked.say(l, &[("question", question.as_str())])
        },
        PlanEvent::Decided { question } => {
            W::ActivityDecided.say(l, &[("question", question.as_str())])
        },
        PlanEvent::Answered { question } => {
            W::ActivityAnswered.say(l, &[("question", question.as_str())])
        },
    }
}

pub(super) fn activity(
    t: &Tokens,
    list: &[PlanActivityLine],
    (size, l): (SizeClass, Locale),
) -> El {
    if list.is_empty() {
        return muted_line(t, "plan-activity-empty", W::ActivityEmpty.text(l), size);
    }
    col()
        .key("plan-activity")
        .role("list")
        .label(W::TabActivity.text(l))
        .w_full()
        .gap(t.layout.space.xxs)
        .children(list.iter().enumerate().map(|(i, line)| {
            let said = W::ActivityLine.say(
                l,
                &[
                    ("who", line.who.as_str()),
                    ("ago", &ago_in(l, line.at)),
                    ("what", &event_words(&line.event, l)),
                ],
            );
            typography::meta(t, size, said.clone())
                .key(format!("plan-activity-{i}"))
                .role("listitem")
                .label(said)
                .wrap()
        }))
}
