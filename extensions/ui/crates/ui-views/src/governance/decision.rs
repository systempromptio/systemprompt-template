//! One decision opened in the working pane, as a record rather than a row:
//! its outcome and the call under one heading, then a section card of fact
//! rows (the call, the rule that decided it, where that rule is set, when)
//! and, on a denial, why in a sentence and Ask for access where the host can
//! send it. It holds up from the pane's narrowest width: every value wraps.

use systemprompt_models::session::rules::Action;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::page::{Page, Place, fact_row, section_card};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use super::rows::action_chip;
use super::states::{muted_line, touch_height};
use super::strings::{self, GovernanceWords as W};
use super::{Dispatch, GovernanceDetail, GovernanceIntent, GovernorDecision};

pub const DECISION_KEY: &str = "governance-decision";

fn facts(t: &Tokens, d: &GovernorDecision, size: SizeClass, l: Locale) -> El {
    let call = format!("{} {}", d.tool, d.subject);
    let when = strings::ago_in(l, d.ago);
    let mut rows = vec![
        fact_row(
            t,
            size,
            "decision-fact-call",
            (strings::word(l, W::ColCall), call.as_str()),
        ),
        fact_row(
            t,
            size,
            "decision-fact-rule",
            (
                strings::word(l, W::ColRule),
                strings::scope(l, &d.rule).as_str(),
            ),
        ),
        fact_row(
            t,
            size,
            "decision-fact-source",
            (strings::word(l, W::SetBy), strings::source_in(l, d.source)),
        ),
        fact_row(
            t,
            size,
            "decision-fact-when",
            (strings::word(l, W::ColWhen), when.as_str()),
        ),
    ];
    if d.rule.action == Action::Deny {
        rows.push(fact_row(
            t,
            size,
            "decision-fact-why",
            (
                strings::word(l, W::Reason),
                strings::denial(l, &d.rule, d.source).as_str(),
            ),
        ));
    }
    section_card(t, "decision-facts", (None, None), rows)
}

pub fn decision_detail<S: 'static>(
    t: &Tokens,
    model: &GovernanceDetail,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let l = model.line.locale;
    let Some(d) = model.decisions.first() else {
        return Page::new(DECISION_KEY, strings::word(l, W::Detail))
            .child(muted_line(
                t,
                "decision-missing",
                strings::word(l, W::NoDecisions),
                size,
            ))
            .place(Place::Pane)
            .size_class(size)
            .locale(l)
            .build(t);
    };
    let outcome = strings::decided(l, d.rule.action);
    let key = format!("decision-{}", d.id.as_str());
    let chip = row().key("decision-outcome").child(action_chip(
        t,
        format!("{key}-action"),
        d.rule.action,
        outcome,
        size,
    ));
    let ask = (model.ask && d.rule.action == Action::Deny).then(|| {
        let id = d.id.clone();
        ButtonProps::new(format!("{key}-ask"), strings::word(l, W::AskAccess))
            .kind(ButtonKind::Secondary)
            .view(t, move |state: &mut S| {
                send(state, GovernanceIntent::AskForAccess(id.clone()));
            })
            .min_h(touch_height(t, size))
    });
    Page::new(DECISION_KEY, format!("{} {}", d.tool, d.subject))
        .child(chip)
        .child(facts(t, d, size, l))
        .children(ask.map(|a| row().key("decision-actions").child(a)))
        .place(Place::Pane)
        .size_class(size)
        .locale(l)
        .build(t)
}
