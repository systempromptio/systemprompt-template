//! The plans panel in the working pane: by where the read stands skeleton
//! rows, the failure with Try again, the refusal with Ask for access, an
//! offline line over what was last read, or the conversation's plans; with
//! a plan open, that plan (see `plan`).

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::look::{press, standing_chip, standing_word};
use super::plan::open_plan;
use super::revise::Field;
use super::words::PlanWords as W;
use super::{PlanSummary, PlansPanelIntent, PlansPanelModel};
use crate::governance::{
    Failure, PageLoad, failed_in, muted_line, refused_in, skeleton_rows_in, stale_line_in,
    two_line_height,
};

pub const PLANS_PANEL_KEY: &str = "plans-panel";

type Send<S> = fn(&mut S, PlansPanelIntent);

/// What the panel borrows each frame: the field to ask for changes in and
/// where presses go.
#[derive(Debug)]
pub struct PlansPanelHost<'a, S> {
    pub revise: &'a TextEdit,
    pub revise_lens: fn(&mut S) -> &mut TextEdit,
    pub send: fn(&mut S, PlansPanelIntent),
}

// Why: the placeholder count fills a phone's first screen of rows.
const SKELETON_ROWS: usize = 3;

pub(super) fn summary_words(plan: &PlanSummary, l: Locale) -> String {
    let mut parts = vec![
        standing_word(plan.standing).text(l).to_owned(),
        W::Phases.say(
            l,
            &[
                ("done", &plan.done.to_string()),
                ("total", &plan.total.to_string()),
            ],
        ),
    ];
    if plan.to_decide > 0 {
        parts.push(W::Decide.say(l, &[("count", &plan.to_decide.to_string())]));
    }
    if let Some(phase) = &plan.blocked {
        parts.push(W::ListBlocked.say(l, &[("phase", phase.as_str())]));
    }
    parts.join(", ")
}

fn plan_row<S: 'static>(
    t: &Tokens,
    plan: &PlanSummary,
    (size, l): (SizeClass, Locale),
    send: Send<S>,
) -> El {
    let s = &t.layout.space;
    let id = plan.dir.as_str();
    let open = plan.dir.clone();
    let words = summary_words(plan, l);
    row()
        .key(format!("plan-{id}"))
        .role("button")
        .label(format!("{}, {words}", plan.title))
        .focusable(true)
        .on_press(move |state: &mut S| send(state, PlansPanelIntent::Open(open.clone())))
        .w_full()
        .min_h(two_line_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .gap(s.xxs)
                .child(
                    typography::body_strong(t, size, plan.title.clone())
                        .key(format!("plan-{id}-title"))
                        .truncate()
                        .a11y_hidden(),
                )
                .child(
                    typography::meta(t, size, words)
                        .key(format!("plan-{id}-meta"))
                        .wrap()
                        .a11y_hidden(),
                ),
        )
        .child(
            standing_chip(t, &format!("plan-{id}-standing"), plan.standing, size, l).a11y_hidden(),
        )
}

fn list<S: 'static>(
    t: &Tokens,
    model: &PlansPanelModel,
    size: SizeClass,
    send: Send<S>,
) -> Vec<El> {
    let l = model.locale;
    if model.plans.is_empty() {
        return vec![muted_line(t, "plans-panel-empty", W::Empty.text(l), size)];
    }
    let count = model.plans.len();
    let said = if count == 1 {
        W::ListOne.text(l).to_owned()
    } else {
        W::ListMany.say(l, &[("count", &count.to_string())])
    };
    vec![
        typography::meta(t, size, said).key("plans-panel-count"),
        col()
            .key("plans-panel-list")
            .role("list")
            .label(W::Title.text(l))
            .w_full()
            .gap(t.layout.space.xxs)
            .children(
                model
                    .plans
                    .iter()
                    .map(|plan| plan_row(t, plan, (size, l), send)),
            ),
    ]
}

fn content<S: 'static>(
    t: &Tokens,
    model: &PlansPanelModel,
    (size, field): (SizeClass, Field<'_, S>),
    send: Send<S>,
) -> Vec<El> {
    if let Some(plan) = &model.open {
        return open_plan(t, model, plan, (size, send), field);
    }
    list(t, model, size, send)
}

fn by_load<S: 'static>(
    t: &Tokens,
    model: &PlansPanelModel,
    (size, field): (SizeClass, Field<'_, S>),
    send: Send<S>,
) -> Vec<El> {
    let l = model.locale;
    let key = PLANS_PANEL_KEY;
    let button = |name: &str, word: W, intent: PlansPanelIntent| {
        press(
            t,
            (
                &format!("{key}-{name}"),
                word.text(l),
                ButtonKind::Secondary,
            ),
            (false, false),
            size,
            (send, intent),
        )
    };
    match &model.load {
        PageLoad::Loading => vec![skeleton_rows_in(
            t,
            &format!("{key}-loading"),
            (SKELETON_ROWS, two_line_height(t, size)),
            t.kit.c.layer_01,
            l,
        )],
        PageLoad::Failed { cause } => {
            let failure = Failure {
                key: &format!("{key}-failed"),
                title: W::Unavailable.text(l),
                cause,
            };
            vec![failed_in(
                t,
                &failure,
                size,
                button("retry", W::Retry, PlansPanelIntent::Refresh),
                l,
            )]
        },
        PageLoad::Refused(refusal) => {
            let ask = button("ask", W::AskAccess, PlansPanelIntent::AskAccess);
            vec![refused_in(
                t,
                (&format!("{key}-refused"), refusal),
                size,
                ask,
                l,
            )]
        },
        PageLoad::Stale { since, cause } => {
            let mut out = vec![stale_line_in(
                t,
                &format!("{key}-stale"),
                (*since, cause),
                size,
                l,
            )];
            out.extend(content(t, model, (size, field), send));
            out
        },
        PageLoad::Offline => {
            let line = InlineNotice::new(format!("{key}-offline"), W::Offline.text(l))
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Polite);
            let mut out = vec![line];
            out.extend(content(t, model, (size, field), send));
            out
        },
        PageLoad::Empty => vec![muted_line(t, "plans-panel-empty", W::Empty.text(l), size)],
        PageLoad::Ready => content(t, model, (size, field), send),
    }
}

#[must_use]
pub fn plans_panel<S: 'static>(
    t: &Tokens,
    model: &PlansPanelModel,
    send: Send<S>,
    size: SizeClass,
) -> El {
    drawn(t, model, (size, None), send)
}

#[must_use]
pub fn plans_panel_in<S: 'static>(
    t: &Tokens,
    model: &PlansPanelModel,
    host: &PlansPanelHost<'_, S>,
    size: SizeClass,
) -> El {
    drawn(
        t,
        model,
        (size, Some((host.revise, host.revise_lens))),
        host.send,
    )
}

fn drawn<S: 'static>(
    t: &Tokens,
    model: &PlansPanelModel,
    (size, field): (SizeClass, Field<'_, S>),
    send: Send<S>,
) -> El {
    let l = model.locale;
    let s = &t.layout.space;
    let title = W::Title.text(l);
    let heading = typography::section_title(t, size, title)
        .key("plans-panel-heading")
        .role("heading")
        .label(title)
        .level(1)
        .focusable(true);
    col()
        .key(PLANS_PANEL_KEY)
        .role("region")
        .label(title)
        .busy(matches!(model.load, PageLoad::Loading))
        .w_full()
        .gap(s.md)
        .px(s.md)
        .py(s.md)
        .child(heading)
        .children(by_load(t, model, (size, field), send))
}
