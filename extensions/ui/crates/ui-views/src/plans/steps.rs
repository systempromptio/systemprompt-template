//! The Phases section: each phase with its number, title and status, who
//! does it and how it is checked, why it waits or is blocked or that it was
//! cut short, the presses its status allows (a press being carried out is
//! busy, the rest wait for it), and on a retry the model to run it with.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::look::{press, status_chip, status_word, step_facts};
use super::run::{PlanModel, chosen_model, model_word, step_actions, wait_words};
use super::words::PlanWords as W;
use super::{PlanDetail, PlanStep, PlanStepStatus, PlansPanelIntent as I, PlansPanelModel};

type Send<S> = fn(&mut S, I);

const fn look_of(intent: &I) -> (&'static str, W, ButtonKind) {
    match intent {
        I::ApproveStep(_) => ("approve", W::Approve, ButtonKind::Primary),
        I::RunStep(_) => ("run", W::RunStep, ButtonKind::Secondary),
        I::RetryStep(_) => ("retry", W::RetryStep, ButtonKind::Secondary),
        I::MarkDone(_) => ("done", W::MarkDone, ButtonKind::Primary),
        _ => ("cancel", W::CancelStep, ButtonKind::Ghost),
    }
}

// Why: the press being carried out is busy; every other waits for it.
pub(super) fn press_state(model: &PlansPanelModel, intent: &I) -> (bool, bool) {
    let this = model.pressing.as_ref() == Some(intent);
    (model.busy && !this, this)
}

fn models<S: 'static>(
    t: &Tokens,
    model: &PlansPanelModel,
    step: &PlanStep,
    size: SizeClass,
    send: Send<S>,
) -> El {
    let l = model.locale;
    let id = step.id.as_str();
    let chosen = chosen_model(model, step);
    let title = W::RetryModel.text(l);
    row()
        .key(format!("plan-step-{id}-models"))
        .role("radiogroup")
        .label(title)
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .flex_wrap()
        .justify_end()
        .child(typography::caption(t, size, title).a11y_hidden())
        .children(PlanModel::ALL.into_iter().map(|each| {
            let name = model_word(each).text(l);
            let on = each == chosen;
            let kind = if on {
                ButtonKind::Secondary
            } else {
                ButtonKind::Ghost
            };
            let said = if on {
                W::ModelChosen.say(l, &[("model", name)])
            } else {
                name.to_owned()
            };
            press(
                t,
                (
                    &format!("plan-step-{id}-model-{}", each.as_str()),
                    name,
                    kind,
                ),
                (model.busy, false),
                size,
                (send, I::PickModel(step.id.clone(), each)),
            )
            .role("radio")
            .label(said)
        }))
}

// Why: the lines that say why a phase stands where it does.
fn notes(
    t: &Tokens,
    mut card: El,
    step: &PlanStep,
    model: &PlansPanelModel,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let id = step.id.as_str();
    if let (PlanStepStatus::Blocked, Some(why)) = (step.status, &step.why) {
        card = card.child(
            typography::caption(t, size, W::Why.say(l, &[("why", why.as_str())]))
                .key(format!("plan-step-{id}-why"))
                .wrap(),
        );
    }
    if let Some(said) = wait_words(step, model.runner, l) {
        card = card.child(
            typography::caption(t, size, said)
                .key(format!("plan-step-{id}-wait"))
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
    card
}

fn step_row<S: 'static>(
    t: &Tokens,
    step: &PlanStep,
    (plan, model): (&PlanDetail, &PlansPanelModel),
    size: SizeClass,
    send: Send<S>,
) -> El {
    let l: Locale = model.locale;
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
    card = notes(t, card, step, model, size);
    let actions = step_actions(step, plan.summary.standing);
    if actions.iter().any(|a| matches!(a, I::RetryStep(_))) {
        card = card.child(models(t, model, step, size, send));
    }
    if actions.is_empty() {
        return card;
    }
    card.child(
        row()
            .key(format!("plan-step-{id}-actions"))
            .w_full()
            .gap(s.xs)
            .flex_wrap()
            .justify_end()
            .children(actions.into_iter().map(|intent| {
                let (name, word, kind) = look_of(&intent);
                let state = press_state(model, &intent);
                press(
                    t,
                    (&format!("plan-step-{id}-{name}"), word.text(l), kind),
                    state,
                    size,
                    (send, intent),
                )
            })),
    )
}

pub(super) fn steps<S: 'static>(
    t: &Tokens,
    plan: &PlanDetail,
    model: &PlansPanelModel,
    size: SizeClass,
    send: Send<S>,
) -> El {
    col()
        .key("plan-steps")
        .role("list")
        .label(W::TabPhases.text(model.locale))
        .w_full()
        .gap(t.layout.space.sm)
        .children(
            plan.steps
                .iter()
                .map(|step| step_row(t, step, (plan, model), size, send)),
        )
}
