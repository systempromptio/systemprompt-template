//! The runs list and one run: its header, its log in order as it streams,
//! its outputs, steering and a cancel that asks once and shows in flight
//! until the instance confirms.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography::{body, meta, section_title};

use super::Ctx;
use super::approvals::badge_tone;
use super::states::{Empty, listed, page};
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
    ListRow::new(format!("run-{}", run.id), run.title.clone())
        .subtitle(format!("{} · {}", run.agent, run.mode))
        .meta(relative(c.now, run.updated_at))
        .trailing(
            Chip::new("state", run.state.clone())
                .tone(badge_tone(run.tone))
                .build(c.t),
        )
        .tall()
        .on_press(move |s: &mut PhoneState| s.open_run(id.clone()))
        .build(c.t)
        .role("button")
        .min_h(c.size.hit_target(c.t))
        .label(words)
        .matched(format!("run/{}", run.id))
}

/// The runs list.
pub fn list(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.runs;
    let rows = model.rows.iter().map(|run| run_row(c, run)).collect();
    let empty = Empty {
        what: "runs",
        title: "No runs yet",
        next: "Runs started on the instance or from the desktop appear here.",
    };
    let mut children = Vec::new();
    if let Some(why) = &model.start_blocked {
        children.push(
            InlineNotice::new("start-blocked", why.clone())
                .size_class(c.size)
                .build(c.t),
        );
    }
    children.extend(listed(c, &model.phase, rows, &empty, &Screen::Runs));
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
    page(c, "runs-list", "Runs", children)
}

fn event_row(c: &Ctx<'_>, event: &EventLine, prefix: &str) -> El {
    let words = format!("{}: {} at {}", event.kind, event.text, absolute(event.at));
    row()
        .key(format!("{prefix}-{}", event.seq))
        .w_full()
        .gap(c.t.layout.space.sm)
        .label(words)
        .child(Chip::new("kind", event.kind.clone()).build(c.t))
        .child(
            body(c.t, c.size, event.text.clone())
                .wrap()
                .shrink()
                .grow(1.0)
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
        out.push(meta(c.t, c.size, "This run has finished.").key("run-finished"));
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

/// One run.
pub fn detail(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.run;
    let mut children = Vec::new();
    if let Some(header) = &model.header {
        let words = format!(
            "{} by {}, {}. Started {}.",
            header.mode,
            header.agent,
            header.state,
            absolute(header.created_at)
        );
        children.push(
            col()
                .key("run-header")
                .w_full()
                .matched(format!("run/{}", header.id))
                .child(
                    meta(c.t, c.size, words.clone())
                        .key("run-facts")
                        .label(words)
                        .wrap(),
                ),
        );
    }
    let log = model
        .events
        .iter()
        .filter(|event| !event.text.is_empty())
        .map(|event| event_row(c, event, "event"))
        .collect();
    let empty = Empty {
        what: "the run",
        title: "Nothing has happened yet",
        next: "Events appear here as the run streams them.",
    };
    children.push(section_title(c.t, c.size, "Log").key("log-heading"));
    children.push(
        col()
            .key("log")
            .w_full()
            .gap(c.t.layout.space.xs)
            .live_region(LiveRegion::Polite)
            .children(listed(
                c,
                &model.phase,
                log,
                &empty,
                &Screen::Run(model.id.clone()),
            )),
    );
    if !model.outputs.is_empty() {
        children.push(section_title(c.t, c.size, "Outputs").key("outputs-heading"));
        children.extend(
            model
                .outputs
                .iter()
                .map(|event| event_row(c, event, "output")),
        );
    }
    children.extend(controls(c, s));
    page(c, "run-detail", "Run", children)
}
