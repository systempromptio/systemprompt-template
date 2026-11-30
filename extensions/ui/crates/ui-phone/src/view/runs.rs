//! The runs list and one run on the grouped ground: runs as avatar rows
//! with their state as a small mark, then one run's header, its log in
//! order as it streams, its outputs, steering and a cancel that asks once
//! and shows in flight until the instance confirms.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, text};

use super::Ctx;
use super::approvals::tone_mark;
use super::states::{Empty, carded, grouped_page};
use crate::clock::{absolute, relative};
use crate::model::{EventLine, RunRow};
use crate::route::Screen;
use crate::state::PhoneState;

fn run_row(c: &Ctx<'_>, run: &RunRow) -> El {
    let id = run.id.clone();
    let mut words = format!(
        "{}, {}, {} by {}, updated {}",
        run.title,
        run.state,
        run.mode,
        run.agent,
        absolute(run.updated_at)
    );
    if run.pending > 0 {
        words.push_str(&format!(", {} waiting for approval", run.pending));
    }
    let mut entry = GroupedRow::new(format!("run-{}", run.id), run.title.clone())
        .subtitle(format!("{} · {} · {}", run.state, run.agent, run.mode))
        .leading(Avatar::new(run.agent.clone(), run.agent.clone()).build(c.t))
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

pub fn list(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.runs;
    let rows = model.rows.iter().map(|run| run_row(c, run)).collect();
    let empty = Empty {
        what: "runs",
        title: "No runs yet.",
        next: "Runs started on the instance or from the desktop appear here.",
        leading: Some(Avatar::default_side(c.t)),
    };
    let mut children = Vec::new();
    if let Some(why) = &model.start_blocked {
        children.push(
            InlineNotice::new("start-blocked", why.clone())
                .size_class(c.size)
                .build(c.t),
        );
    }
    children.extend(carded(c, &model.phase, rows, &empty, &Screen::Runs));
    if model.has_more && model.phase.shows_rows() {
        children.push(super::touch(
            ButtonProps::new("more-runs", "Show older runs")
                .size(super::control(c.size))
                .kind(ButtonKind::Ghost)
                .view(c.t, |s: &mut PhoneState| {
                    s.send(crate::state::Intent::MoreRuns)
                }),
            c,
        ));
    }
    grouped_page(c, s, "runs-list", "Runs", children)
}

fn event_row(c: &Ctx<'_>, event: &EventLine, prefix: &str) -> El {
    let t = c.t;
    let p = &t.phone;
    let sp = &t.layout.space;
    let words = format!("{}: {} at {}", event.kind, event.text, absolute(event.at));
    col()
        .key(format!("{prefix}-{}", event.seq))
        .w_full()
        .px(sp.md)
        .py(sp.sm)
        .gap(sp.xxs)
        .label(words)
        .child(
            text(event.kind.clone())
                .font(t.kit.ty.text_small_medium)
                .color(p.text_tertiary)
                .a11y_hidden(),
        )
        .child(
            text(event.text.clone())
                .font(t.kit.ty.ui)
                .color(p.text)
                .wrap()
                .a11y_hidden(),
        )
}

fn controls(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let model = &s.run;
    let mut out = Vec::new();
    if let Some(why) = &model.fault {
        out.push(
            Callout::new(
                "run-refused",
                CalloutTone::Danger,
                "The instance refused that",
                why.clone(),
            )
            .size_class(c.size)
            .build(c.t),
        );
    }
    if model.finished {
        out.push(
            text("This run has finished.")
                .key("run-finished")
                .font(c.t.kit.ty.ui)
                .color(c.t.phone.text_tertiary)
                .px(c.t.layout.space.md),
        );
        return out;
    }
    out.push(
        TextFieldProps::new("steer", "Steer the run")
            .placeholder("Tell the agent what to do next")
            .view(c.t, &s.steer, |s: &mut PhoneState| &mut s.steer),
    );
    out.push(super::touch(
        ButtonProps::new("steer-send", "Send")
            .size(super::control(c.size))
            .kind(ButtonKind::Primary)
            .view(c.t, PhoneState::steer_run),
        c,
    ));
    if s.confirm_cancel {
        out.push(
            Callout::new(
                "cancel-confirm",
                CalloutTone::Warning,
                "Cancel this run?",
                "The agent stops where it is.",
            )
            .next_step("Press Cancel run again to stop it, or Back to keep it running.")
            .size_class(c.size)
            .build(c.t),
        );
    }
    out.push(super::touch(
        ButtonProps::new("cancel-run", "Cancel run")
            .size(super::control(c.size))
            .kind(ButtonKind::Danger)
            .busy(model.cancelling)
            .disabled(model.cancelling)
            .view(c.t, PhoneState::cancel_run),
        c,
    ));
    out
}

fn header(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    let header = s.run.header.as_ref()?;
    let t = c.t;
    let words = format!(
        "{} by {}, {}. Started {}.",
        header.mode,
        header.agent,
        header.state,
        absolute(header.created_at)
    );
    Some(
        GroupedCard::new("run-header", grouped::inset(t, None))
            .rows([GroupedRow::new("run-facts", header.state.clone())
                .subtitle(format!("{} by {}", header.mode, header.agent))
                .leading(Avatar::new(header.agent.clone(), header.agent.clone()).build(t))
                .meta(relative(c.now, header.created_at))
                .label(words)
                .build(t)])
            .build(t),
    )
}

pub fn detail(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.run;
    let mut children = Vec::new();
    children.extend(header(c, s));
    let log = model
        .events
        .iter()
        .filter(|event| !event.text.is_empty())
        .map(|event| event_row(c, event, "event"))
        .collect();
    let empty = Empty {
        what: "the run",
        title: "Nothing has happened yet.",
        next: "Events appear here as the run streams them.",
        leading: None,
    };
    children.push(grouped::section_label(c.t, "log-heading", "Log"));
    children.push(
        col()
            .key("log")
            .w_full()
            .live_region(LiveRegion::Polite)
            .children(carded(
                c,
                &model.phase,
                log,
                &empty,
                &Screen::Run(model.id.clone()),
            )),
    );
    if !model.outputs.is_empty() {
        children.push(grouped::section_label(c.t, "outputs-heading", "Outputs"));
        children.push(
            GroupedCard::new("outputs", grouped::inset(c.t, None))
                .rows(
                    model
                        .outputs
                        .iter()
                        .map(|event| event_row(c, event, "output")),
                )
                .build(c.t),
        );
    }
    children.extend(controls(c, s));
    grouped_page(c, s, "run-detail", "Run", children)
}
