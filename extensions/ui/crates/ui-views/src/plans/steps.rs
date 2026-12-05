//! The Phases section: each phase with its number, title and status, who
//! does it and how it is checked, why it is blocked or that it was cut
//! short, and the presses its status allows.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::look::{press, status_chip, status_word, step_facts};
use super::words::PlanWords as W;
use super::{PlanStanding, PlanStep, PlanStepStatus, PlansPanelIntent as I};

type Send<S> = fn(&mut S, I);

fn step_presses(step: &PlanStep, standing: PlanStanding) -> Vec<(&'static str, W, ButtonKind, I)> {
    let id = step.id.clone();
    let live = !matches!(
        standing,
        PlanStanding::Draft | PlanStanding::Cancelled | PlanStanding::Finished
    );
    let mut out = Vec::new();
    if !live {
        return out;
    }
    if step.needs_ok {
        out.push((
            "approve",
            W::Approve,
            ButtonKind::Primary,
            I::ApproveStep(id.clone()),
        ));
    }
    match step.status {
        PlanStepStatus::Pending | PlanStepStatus::Interrupted => {
            out.push((
                "run",
                W::RunStep,
                ButtonKind::Secondary,
                I::RunStep(id.clone()),
            ));
        },
        PlanStepStatus::Blocked => out.push((
            "retry",
            W::RetryStep,
            ButtonKind::Secondary,
            I::RetryStep(id.clone()),
        )),
        PlanStepStatus::Person => out.push((
            "done",
            W::MarkDone,
            ButtonKind::Primary,
            I::MarkDone(id.clone()),
        )),
        _ => {},
    }
    if !step.status.ended() {
        out.push((
            "cancel",
            W::CancelStep,
            ButtonKind::Ghost,
            I::CancelStep(id),
        ));
    }
    out
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn step_row<S: 'static>(
    t: &Tokens,
    step: &PlanStep,
    (standing, busy, runner): (PlanStanding, bool, bool),
    (size, l): (SizeClass, Locale),
    send: Send<S>,
) -> El {
    let s = &t.layout.space;
    let id = step.id.as_str();
    let heading = format!("{} {}", step.number, step.title);
    let facts = step_facts(step, l);
    let spoken = format!("{heading}, {}, {facts}", status_word(step.status).text(l));
    let mut card = col()
        .key(format!("plan-step-{id}"))
        .role("listitem")
        .label(spoken)
        .w_full()
        .gap(s.xxs)
        .child(
            row()
                .w_full()
                .gap(s.sm)
                .center_y()
                .child(
                    typography::body_strong(t, size, heading)
                        .key(format!("plan-step-{id}-title"))
                        .wrap()
                        .grow(1.0),
                )
                .child(status_chip(
                    t,
                    &format!("plan-step-{id}-status"),
                    step.status,
                    size,
                    l,
                )),
        )
        .child(
            typography::meta(t, size, facts)
                .key(format!("plan-step-{id}-facts"))
                .wrap(),
        );
    if let (PlanStepStatus::Blocked, Some(why)) = (step.status, &step.why) {
        card = card.child(
            typography::caption(t, size, W::Why.say(l, &[("why", why.as_str())]))
                .key(format!("plan-step-{id}-why"))
                .wrap(),
        );
    }
    if step.status == PlanStepStatus::Interrupted {
        card = card.child(
            typography::caption(t, size, W::Interrupted.text(l))
                .key(format!("plan-step-{id}-interrupted"))
                .wrap(),
        );
    }
    let presses = step_presses(step, standing);
    if presses.is_empty() {
        return card;
    }
    card.child(
        row()
            .key(format!("plan-step-{id}-actions"))
            .w_full()
            .gap(s.xs)
            .flex_wrap()
            .justify_end()
            .children(presses.into_iter().map(|(name, word, kind, intent)| {
                let off = busy || (!runner && intent.needs_runner());
                press(
                    t,
                    (&format!("plan-step-{id}-{name}"), word.text(l), kind),
                    (off, false),
                    size,
                    (send, intent),
                )
            })),
    )
}

pub(super) fn steps<S: 'static>(
    t: &Tokens,
    list: &[PlanStep],
    facts: (PlanStanding, bool, bool),
    (size, l): (SizeClass, Locale),
    send: Send<S>,
) -> El {
    col()
        .key("plan-steps")
        .role("list")
        .label(W::TabPhases.text(l))
        .w_full()
        .gap(t.layout.space.sm)
        .children(
            list.iter()
                .map(|step| step_row(t, step, facts, (size, l), send)),
        )
}
