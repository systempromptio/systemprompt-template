//! One plan open in the panel: Back, its title and standing, its level and
//! who proposed it, the banner its standing calls for, the presses the
//! standing allows (Activate and Ask for changes on a draft; Run all, Run
//! the next phase, Pause and Cancel once active), the field to ask for
//! changes, then the tabs. With no plan runner the presses stay drawn and a
//! press is answered Withheld, the reason said aloud.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::TabsProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::changes::changes;
use super::decisions::{activity, decisions};
use super::look::{level_word, press, standing_chip};
use super::measure::{progress_of, progress_words};
use super::revise::{Field, revise};
use super::steps::{press_state, steps};
use super::words::PlanWords as W;
use super::{PlanDetail, PlanStanding, PlanTab, PlansPanelIntent as I, PlansPanelModel};

type Send<S> = fn(&mut S, I);

fn banner(plan: &PlanDetail, l: Locale) -> Option<String> {
    let summary = &plan.summary;
    let pending = plan
        .decisions
        .iter()
        .filter(|d| d.status == super::PlanDecisionStatus::Pending)
        .count();
    match summary.standing {
        PlanStanding::Draft => Some(W::BannerDraft.text(l).to_owned()),
        PlanStanding::Paused => Some(W::BannerPaused.text(l).to_owned()),
        PlanStanding::Finished => Some(W::BannerFinished.say(
            l,
            &[
                ("done", &summary.done.to_string()),
                ("total", &summary.total.to_string()),
            ],
        )),
        PlanStanding::Blocked => summary
            .blocked
            .as_ref()
            .map(|p| W::BannerBlocked.say(l, &[("phase", p.as_str())])),
        _ if pending > 0 => Some(W::BannerQuestions.say(l, &[("count", &pending.to_string())])),
        _ => None,
    }
}

fn plan_presses(standing: PlanStanding) -> Vec<(&'static str, W, ButtonKind, I)> {
    match standing {
        PlanStanding::Draft => vec![
            ("revise", W::Revise, ButtonKind::Ghost, I::Revise),
            ("cancel", W::CancelPlan, ButtonKind::Ghost, I::CancelPlan),
            ("activate", W::Activate, ButtonKind::Primary, I::Activate),
        ],
        PlanStanding::Running => vec![
            ("cancel", W::CancelPlan, ButtonKind::Ghost, I::CancelPlan),
            ("pause", W::Pause, ButtonKind::Secondary, I::Pause),
        ],
        PlanStanding::Active
        | PlanStanding::Paused
        | PlanStanding::Waiting
        | PlanStanding::Blocked => vec![
            ("cancel", W::CancelPlan, ButtonKind::Ghost, I::CancelPlan),
            ("next", W::RunNext, ButtonKind::Secondary, I::RunNext),
            ("all", W::RunAll, ButtonKind::Primary, I::RunAll),
        ],
        PlanStanding::Cancelled | PlanStanding::Finished => Vec::new(),
    }
}

fn head<S: 'static>(
    t: &Tokens,
    model: &PlansPanelModel,
    plan: &PlanDetail,
    (size, send): (SizeClass, Send<S>),
) -> El {
    let l = model.locale;
    let s = &t.layout.space;
    let summary = &plan.summary;
    let who = if plan.by_ai { W::ByAi } else { W::ByPerson };
    let meta = format!("{}, {}", level_word(plan.level).text(l), who.text(l));
    let statuses: Vec<_> = plan.steps.iter().map(|step| step.status).collect();
    let progress = progress_words(&progress_of(&statuses), l);
    col()
        .key("plan-head")
        .w_full()
        .gap(s.xs)
        .child(press(
            t,
            ("plan-back", W::Back.text(l), ButtonKind::Ghost),
            (false, false),
            size,
            (send, I::Back),
        ))
        .child(
            row()
                .w_full()
                .gap(s.sm)
                .center_y()
                .flex_wrap()
                .child(
                    typography::item_title(t, size, summary.title.clone())
                        .key("plan-title")
                        .role("heading")
                        .label(summary.title.clone())
                        .level(2)
                        .wrap()
                        .grow(1.0),
                )
                .child(
                    standing_chip(t, "plan-standing", summary.standing, size, l)
                        .live_region(LiveRegion::Polite),
                ),
        )
        .child(typography::meta(t, size, meta).key("plan-meta").wrap())
        .child(
            typography::meta(t, size, progress)
                .key("plan-progress")
                .wrap(),
        )
        .child(
            typography::body(t, size, plan.goal.clone())
                .key("plan-goal")
                .wrap(),
        )
}

fn tabs<S: 'static>(t: &Tokens, model: &PlansPanelModel, send: Send<S>) -> El {
    let l = model.locale;
    let names = vec![
        W::TabPhases.text(l).to_owned(),
        W::TabDecisions.text(l).to_owned(),
        W::TabActivity.text(l).to_owned(),
        W::TabChanges.text(l).to_owned(),
    ];
    let at = PlanTab::ALL
        .iter()
        .position(|tab| *tab == model.tab)
        .unwrap_or_default();
    TabsProps::new("plan-tabs", W::Tabs.text(l), names)
        .selected(at)
        .panel("plan-section")
        .view(t, move |s: &mut S, index| {
            if let Some(tab) = PlanTab::ALL.get(index) {
                send(s, I::Tab(*tab));
            }
        })
}

pub(super) fn open_plan<S: 'static>(
    t: &Tokens,
    model: &PlansPanelModel,
    plan: &PlanDetail,
    (size, send): (SizeClass, Send<S>),
    field: Field<'_, S>,
) -> Vec<El> {
    let l = model.locale;
    let mut out = vec![head(t, model, plan, (size, send))];
    if let Some(said) = banner(plan, l) {
        out.push(
            InlineNotice::new("plan-banner", said)
                .size_class(size)
                .build(t),
        );
    }
    if let Some(fault) = &model.fault {
        let said = W::ActionFailed.say(l, &[("reason", fault.as_str())]);
        out.push(
            InlineNotice::new("plan-fault", said)
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Assertive),
        );
    }
    let presses = plan_presses(plan.summary.standing);
    let unoffered = !model.runner && presses.iter().any(|(.., intent)| intent.needs_runner());
    if unoffered {
        let live = if model.withheld {
            LiveRegion::Assertive
        } else {
            LiveRegion::Polite
        };
        out.push(
            InlineNotice::new("plan-no-runner", W::NoRunner.text(l))
                .size_class(size)
                .build(t)
                .live_region(live),
        );
    }
    if !presses.is_empty() {
        out.push(
            row()
                .key("plan-actions")
                .w_full()
                .gap(t.layout.space.xs)
                .flex_wrap()
                .justify_end()
                .children(presses.into_iter().map(|(name, word, kind, intent)| {
                    let state = press_state(model, &intent);
                    press(
                        t,
                        (&format!("plan-{name}"), word.text(l), kind),
                        state,
                        size,
                        (send, intent),
                    )
                })),
        );
    }
    out.extend(revise(t, model, field, (size, send)));
    out.push(tabs(t, model, send));
    let section = match model.tab {
        PlanTab::Phases => steps(t, plan, model, size, send),
        PlanTab::Decisions => decisions(t, &plan.decisions, (size, l), (model.busy, send)),
        PlanTab::Activity => activity(t, &plan.activity, (size, l)),
        PlanTab::Changes => changes(t, plan, model, size, send),
    };
    out.push(
        col()
            .key("plan-section")
            .role("tabpanel")
            .label(W::Tabs.text(l))
            .w_full()
            .child(section),
    );
    out
}
