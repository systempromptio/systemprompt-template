//! The runs panel: the runs of one routine or of every routine, newest
//! first, a filter by state, how many run now in a polite live line, each
//! run's state, timing and unread mark, Open, and Show more.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::frame::{RunPage, RunPagePresses, framed, press};
use super::look::{spoken, state_chip, timing};
use super::words::RunViewWords as W;
use super::{RunsFilter, RunsPanelIntent, RunsPanelModel, RunsScope, ScheduledRunRow};
use crate::governance::two_line_height;

pub const RUNS_PANEL_KEY: &str = "runs-panel";

type Send<S> = fn(&mut S, RunsPanelIntent);

const fn filter_word(filter: RunsFilter) -> W {
    match filter {
        RunsFilter::All => W::FilterAll,
        RunsFilter::Live => W::FilterLive,
        RunsFilter::NeedsYou => W::FilterNeedsYou,
        RunsFilter::Failed => W::FilterFailed,
        RunsFilter::Done => W::FilterDone,
    }
}

fn chip_row<S: 'static, T: Copy + PartialEq + 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    options: &[(T, &'static str)],
    (chosen, size): (T, SizeClass),
    (press, send): (impl Fn(T) -> RunsPanelIntent + Copy + 'static, Send<S>),
) -> El {
    row()
        .key(key.to_owned())
        .role("radiogroup")
        .label(label.to_owned())
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(options.iter().enumerate().map(|(i, (value, word))| {
            let value = *value;
            Chip::new(format!("{key}-{i}"), *word)
                .size(ChipSize::Md)
                .size_class(size)
                .selected(chosen == value)
                .on_press(move |s: &mut S| send(s, press(value)))
                .build(t)
        }))
}

fn controls<S: 'static>(
    t: &Tokens,
    model: &RunsPanelModel,
    (size, send): (SizeClass, Send<S>),
) -> El {
    let l = model.locale;
    let filters: Vec<(RunsFilter, &'static str)> = RunsFilter::ALL
        .iter()
        .map(|f| (*f, filter_word(*f).text(l)))
        .collect();
    let mut part = col()
        .key("runs-panel-controls")
        .w_full()
        .gap(t.layout.space.xs);
    if model.routine.is_some() {
        let scopes = [
            (RunsScope::Routine, W::ScopeRoutine.text(l)),
            (RunsScope::Every, W::ScopeEvery.text(l)),
        ];
        part = part.child(chip_row(
            t,
            ("runs-panel-scope", W::Scope.text(l)),
            &scopes,
            (model.scope, size),
            (RunsPanelIntent::Scope, send),
        ));
    }
    part.child(chip_row(
        t,
        ("runs-panel-filter", W::Filter.text(l)),
        &filters,
        (model.filter, size),
        (RunsPanelIntent::Filter, send),
    ))
}

fn run_row<S: 'static>(
    t: &Tokens,
    run: &ScheduledRunRow,
    (size, l): (SizeClass, Locale),
    send: Send<S>,
) -> El {
    let s = &t.layout.space;
    let id = run.key.as_str();
    let open = run.key.clone();
    let title = match (&run.routine, run.unread) {
        (Some(routine), _) => format!("{routine}: {}", run.title),
        (None, _) => run.title.clone(),
    };
    let copy = col()
        .key(format!("run-{id}-copy"))
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
        .child(
            typography::body_strong(t, size, title)
                .key(format!("run-{id}-title"))
                .truncate()
                .a11y_hidden(),
        )
        .child(
            typography::meta(t, size, timing(run, l))
                .key(format!("run-{id}-meta"))
                .wrap()
                .a11y_hidden(),
        );
    let mut line = row()
        .key(format!("run-{id}"))
        .role("button")
        .label(spoken(run, l))
        .focusable(true)
        .on_press(move |state: &mut S| send(state, RunsPanelIntent::Open(open.clone())))
        .w_full()
        .min_h(two_line_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y();
    if run.unread {
        line = line.child(
            Chip::new(format!("run-{id}-unread"), W::Unread.text(l))
                .size_class(size)
                .build(t)
                .a11y_hidden(),
        );
    }
    line.child(copy)
        .child(state_chip(t, &format!("run-{id}-state"), run.state, size, l).a11y_hidden())
}

fn rows<S: 'static>(
    t: &Tokens,
    model: &RunsPanelModel,
    (size, send): (SizeClass, Send<S>),
) -> Vec<El> {
    let l = model.locale;
    let shown: Vec<&ScheduledRunRow> = model
        .runs
        .iter()
        .filter(|r| model.filter.admits(r.state))
        .collect();
    let live = model.runs.iter().filter(|r| r.state.is_live()).count();
    let mut out = vec![controls(t, model, (size, send))];
    if live > 0 {
        let said = W::LiveCount.say(l, &[("count", &live.to_string())]);
        out.push(
            typography::meta(t, size, said.clone())
                .key("runs-panel-live")
                .role("status")
                .label(said)
                .live_region(LiveRegion::Polite),
        );
    }
    if shown.is_empty() {
        let empty = if model.runs.is_empty() {
            W::Empty
        } else {
            W::EmptyFiltered
        };
        out.push(crate::governance::muted_line(
            t,
            "runs-panel-none",
            empty.text(l),
            size,
        ));
        return out;
    }
    out.push(
        col()
            .key("runs-panel-list")
            .role("list")
            .label(W::Runs.text(l))
            .w_full()
            .gap(t.layout.space.xxs)
            .children(
                shown
                    .into_iter()
                    .map(|run| run_row(t, run, (size, l), send)),
            ),
    );
    if model.more {
        out.push(press(
            t,
            ("runs-panel-more", W::More.text(l), ButtonKind::Ghost),
            (false, model.loading_more),
            size,
            (send, RunsPanelIntent::More),
        ));
    }
    out
}

#[must_use]
pub fn runs_panel<S: 'static>(
    t: &Tokens,
    model: &RunsPanelModel,
    send: Send<S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let title = match (&model.routine, model.scope) {
        (Some(routine), RunsScope::Routine) => W::RunsOf.say(l, &[("routine", routine.as_str())]),
        _ => W::Runs.text(l).to_owned(),
    };
    let page = RunPage {
        key: RUNS_PANEL_KEY,
        title,
        failed: W::PanelFailed,
        empty: W::Empty.text(l).to_owned(),
        locale: l,
    };
    let presses = RunPagePresses {
        send,
        retry: RunsPanelIntent::Refresh,
        ask: RunsPanelIntent::AskAccess,
        trailing: None,
    };
    let body = rows(t, model, (size, send));
    framed(t, &page, (&model.load, size), presses, body)
}
