//! One run on the grouped ground: its header, its log in order as it
//! streams, its outputs (or one muted line when it has none), steering, and
//! apart from it a quiet danger row to cancel, which asks once and shows in
//! flight until the instance confirms.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow, glyphs};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, text};
use systemprompt_ui_sections::conversation::naming::agent_display;

use super::super::Ctx;
use super::super::states::{Empty, carded, empty_line, scroll_page};
use crate::clock::{absolute, relative};
use crate::model::EventLine;
use crate::route::Screen;
use crate::state::PhoneState;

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
            .soft()
            .view(c.t, &s.steer, |s: &mut PhoneState| &mut s.steer),
    );
    out.push(super::super::touch(
        ButtonProps::new("steer-send", "Send")
            .size(super::super::control(c.size))
            .kind(ButtonKind::Primary)
            .view(c.t, PhoneState::steer_run),
        c,
    ));
    out.push(grouped::section_label(
        c.t,
        "cancel-heading",
        "Stop the run",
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
    out.push(cancel(c, model.cancelling));
    out
}

// Why: drawn as Sign out is, a danger-inked row in its own card under its
// own heading, so the destructive action is quiet and apart from Send.
fn cancel(c: &Ctx<'_>, cancelling: bool) -> El {
    let t = c.t;
    let mut entry = GroupedRow::new("cancel-run", "Cancel run")
        .title_ink(Status::Danger.colors(t).fg)
        .label(if cancelling {
            "Cancelling the run"
        } else {
            "Cancel run"
        });
    if !cancelling {
        entry = entry.on_press(PhoneState::cancel_run);
    }
    GroupedCard::new("cancel-card", grouped::inset(t, None))
        .rows([entry.build(t).busy(cancelling)])
        .build(t)
}

fn header(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    let header = s.run.header.as_ref()?;
    let t = c.t;
    let by = agent_display(&header.agent);
    let words = format!(
        "{} by {}, {}. Started {}.",
        header.mode,
        by,
        header.state,
        absolute(header.created_at)
    );
    Some(
        GroupedCard::new("run-header", grouped::inset(t, None))
            .rows([GroupedRow::new("run-facts", header.state.clone())
                .subtitle(format!("{} by {}", header.mode, by))
                .leading(Avatar::new(header.agent.clone(), by).build(t))
                .meta(relative(c.now, header.created_at))
                .label(words)
                .build(t)])
            .build(t),
    )
}

fn outputs(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let model = &s.run;
    if !model.phase.shows_rows() {
        return Vec::new();
    }
    let body = if model.outputs.is_empty() {
        let empty = Empty {
            glyph: &glyphs::PLAY,
            what: "outputs",
            title: "No outputs yet.",
            next: "What the run returns appears here.",
            leading: None,
        };
        col()
            .key("outputs-empty")
            .w_full()
            .child(empty_line(c, &empty))
    } else {
        GroupedCard::new("outputs", grouped::inset(c.t, None))
            .rows(
                model
                    .outputs
                    .iter()
                    .map(|event| event_row(c, event, "output")),
            )
            .build(c.t)
    };
    vec![
        grouped::section_label(c.t, "outputs-heading", "Outputs"),
        body,
    ]
}

pub(crate) fn detail(c: &Ctx<'_>, s: &PhoneState) -> El {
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
        glyph: &glyphs::PLAY,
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
                &model.id.clone().map_or(Screen::Runs, Screen::Run),
            )),
    );
    children.extend(outputs(c, s));
    children.extend(controls(c, s));
    scroll_page(c, s, "run-detail", "Run", children)
}
