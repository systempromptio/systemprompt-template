//! The runs list on the grouped ground: which runs it shows as one compact
//! choice of All, Active and Finished, the press that pushes the start form
//! (or why a run cannot be started here) with the last start's outcome, and
//! the runs as avatar rows with their state in words and as a small mark.
//! One run is [`detail`]; the start form is [`start`].

mod detail;
mod form;
mod start;
mod words;

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::grouped::{self, GroupedRow, glyphs};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::tabs::track::SegmentTrack;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_sections::conversation::naming::{Heading, agent_display, heading};

use super::Ctx;
use super::states::{Empty, carded, scroll_page};
use crate::bind::run_words::RunWords;
use crate::clock::{absolute, relative};
use crate::model::{RunRow, RunScope, StartOutcome, Tone};
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

pub(super) use detail::detail;
pub(super) use start::start;
use words::PhoneRunsWords as W;

// Why: a run's state at a glance; a neutral one carries no mark.
fn tone_mark(c: &Ctx<'_>, key: &str, tone: Tone, words: &str) -> Option<El> {
    let t = c.t;
    let color = match tone {
        Tone::Neutral => return None,
        Tone::Active => t.phone.signal,
        Tone::Waiting => Status::Warning.colors(t).solid,
        Tone::Good => Status::Success.colors(t).solid,
        Tone::Bad => Status::Danger.colors(t).solid,
    };
    Some(grouped::mark(
        t,
        key.to_owned(),
        words.to_owned(),
        color,
        false,
    ))
}

fn run_row(c: &Ctx<'_>, run: &RunRow) -> El {
    let id = run.id.clone();
    let Heading { title, agent } = heading(&run.title, &run.agent);
    let by = agent_display(&run.agent);
    let mut words = W::RowLabel.say(
        c.locale,
        &[
            ("title", &title),
            ("state", &run.state),
            ("mode", &run.mode),
            ("agent", &by),
            ("when", &absolute(run.updated_at)),
        ],
    );
    if run.pending > 0 {
        words.push_str(&W::RowWaiting.say(c.locale, &[("count", &run.pending.to_string())]));
    }
    // Why: whose run it is (where its title is not already the agent),
    // where it stands, and its mode when that is not the usual one: every
    // run started here is Remote, and the run's page says so in its header.
    let usual = RunWords::ModeRemote.text(c.locale);
    let mode = Some(run.mode.as_str()).filter(|mode| *mode != usual);
    let subtitle = [agent.as_deref(), Some(run.state.as_str()), mode]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    let mut entry = GroupedRow::new(format!("run-{}", run.id), title)
        .subtitle(subtitle)
        .leading(Avatar::new(run.agent.clone(), by).build(c.t))
        .meta(relative(c.now, run.updated_at))
        .label(words);
    if let Some(mark) = tone_mark(c, "state", run.tone, &run.state) {
        entry = entry.trailing(mark);
    }
    entry
        .chevron()
        .on_press(move |s: &mut PhoneState| s.open_run(id.clone()))
        .build(c.t)
}

fn scopes(c: &Ctx<'_>, s: &PhoneState) -> El {
    RunScope::ALL
        .into_iter()
        .fold(
            SegmentTrack::new("run-filter", W::ShowRuns.text(c.locale)),
            |track, scope| {
                let label = match scope {
                    RunScope::All => W::All,
                    RunScope::Active => W::Active,
                    RunScope::Finished => W::Finished,
                };
                track.segment(
                    format!("filter-{}", scope.key()),
                    label.text(c.locale),
                    s.runs.scope == scope,
                )
            },
        )
        .view(c.t, |s: &mut PhoneState, at, _| {
            if let Some(scope) = RunScope::ALL.get(at) {
                s.filter_runs(*scope);
            }
        })
}

fn starting(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    if let Some(why) = &s.runs.start_blocked {
        return vec![
            InlineNotice::new("start-blocked", why.clone())
                .size_class(c.size)
                .build(c.t),
        ];
    }
    let mut out = Vec::new();
    if !s.runs.starting && matches!(s.runs.started, Some(StartOutcome::Started { .. })) {
        out.push(
            Callout::new(
                "start-started",
                CalloutTone::Info,
                W::StartedTitle.text(c.locale),
                W::StartedBody.text(c.locale),
            )
            .action(W::OpenRun.text(c.locale), PhoneState::open_started)
            .size_class(c.size)
            .build(c.t),
        );
    }
    out.push(super::touch(
        ButtonProps::new("start-run", W::StartARun.text(c.locale))
            .size(super::control(c.size))
            .kind(ButtonKind::Primary)
            .view(c.t, PhoneState::open_start),
        c,
    ));
    out
}

fn empty(c: &Ctx<'_>, scope: RunScope) -> Empty {
    let (title, next) = match scope {
        RunScope::All => (W::NoRuns, W::RunsAppear),
        RunScope::Active | RunScope::Finished => (W::NoMatch, W::ChooseAll),
    };
    Empty {
        glyph: &glyphs::PLAY,
        what: W::WhatRuns.text(c.locale),
        title: title.text(c.locale),
        next: next.text(c.locale),
        leading: Some(Avatar::default_side(c.t)),
    }
}

pub(super) fn list(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.runs;
    let rows = model.rows.iter().map(|run| run_row(c, run)).collect();
    let empty = empty(c, model.scope);
    let mut children = starting(c, s);
    children.push(scopes(c, s));
    children.push(col().key("run-rows").w_full().children(carded(
        c,
        &model.phase,
        rows,
        &empty,
        &Screen::Runs,
    )));
    if model.has_more && model.phase.shows_rows() {
        children.push(super::touch(
            ButtonProps::new("more-runs", W::ShowOlder.text(c.locale))
                .size(super::control(c.size))
                .kind(ButtonKind::Ghost)
                .view(c.t, |s: &mut PhoneState| s.send(Intent::MoreRuns)),
            c,
        ));
    }
    scroll_page(c, s, "runs-list", W::Runs.text(c.locale), children)
}
