//! The schedules destination on the grouped ground: what the last change
//! came to, the form that creates a schedule or the press that opens it,
//! and each schedule as a row with its agent, cadence and next run, and a
//! pause or resume and a run-now under it, each in flight until the instance
//! answers.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::grouped::{self, GroupedRow};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::states::{Empty, carded, grouped_page};
use super::{Ctx, control, runs, touch};
use crate::clock::{absolute, relative};
use crate::model::{ScheduleNote, ScheduleRow};
use crate::route::Screen;
use crate::state::PhoneState;

fn button(
    c: &Ctx<'_>,
    key: String,
    words: &str,
    busy: bool,
    press: impl Fn(&mut PhoneState) + 'static,
) -> El {
    touch(
        ButtonProps::new(key, words)
            .size(control(c.size))
            .kind(ButtonKind::Secondary)
            .busy(busy)
            .disabled(busy)
            .view(c.t, press),
        c,
    )
}

fn schedule_row(c: &Ctx<'_>, schedule: &ScheduleRow) -> El {
    let t = c.t;
    let when = match (&schedule.paused, schedule.next_at) {
        (Some(paused), _) => paused.clone(),
        (None, Some(next)) => format!("next run {}", absolute(next)),
        (None, None) => "no run planned".to_owned(),
    };
    let mut words = format!(
        "{}, runs {} on {}, {when}",
        schedule.name, schedule.agent, schedule.cadence
    );
    if let Some(last) = schedule.last_at {
        words.push_str(&format!(", last ran {}", absolute(last)));
    }
    let mut entry = GroupedRow::new(format!("schedule-{}", schedule.id), schedule.name.clone())
        .subtitle(format!("{} · {}", schedule.agent, schedule.cadence))
        .label(words);
    entry = match (&schedule.paused, schedule.next_at) {
        (Some(paused), _) => entry.trailing(grouped::mark(
            t,
            "paused",
            paused.clone(),
            Status::Warning.colors(t).solid,
            false,
        )),
        (None, Some(next)) => entry.meta(relative(c.now, next)),
        (None, None) => entry,
    };
    let (id, busy) = (schedule.id.clone(), schedule.changing);
    let toggle = if schedule.paused.is_some() {
        let id = id.clone();
        button(
            c,
            format!("schedule-{}-resume", schedule.id),
            "Resume",
            busy,
            move |s: &mut PhoneState| {
                s.resume_schedule(id.clone());
            },
        )
    } else {
        let id = id.clone();
        button(
            c,
            format!("schedule-{}-pause", schedule.id),
            "Pause",
            busy,
            move |s: &mut PhoneState| {
                s.pause_schedule(id.clone());
            },
        )
    };
    let fire = button(
        c,
        format!("schedule-{}-run", schedule.id),
        "Run now",
        busy,
        move |s: &mut PhoneState| {
            s.run_schedule_now(id.clone());
        },
    );
    let sp = &t.layout.space;
    col()
        .key(format!("schedule-{}-entry", schedule.id))
        .w_full()
        .busy(busy)
        .child(entry.build(t))
        .child(
            row()
                .key("actions")
                .w_full()
                .px(sp.md)
                .pb(sp.sm)
                .gap(sp.sm)
                .child(fire)
                .child(toggle),
        )
}

fn note(c: &Ctx<'_>, note: &ScheduleNote) -> El {
    match note {
        ScheduleNote::Saved { name } => {
            InlineNotice::new("schedule-saved", format!("{name} is saved."))
                .size_class(c.size)
                .build(c.t)
        },
        ScheduleNote::Fired { name, run } => {
            let run = run.clone();
            row()
                .key("schedule-fired-row")
                .w_full()
                .center_y()
                .child(
                    InlineNotice::new("schedule-fired", format!("{name} started a run."))
                        .size_class(c.size)
                        .build(c.t)
                        .grow(1.0)
                        .shrink(),
                )
                .child(touch(
                    ButtonProps::new("open-fired-run", "Open run")
                        .size(control(c.size))
                        .kind(ButtonKind::Ghost)
                        .view(c.t, move |s: &mut PhoneState| s.open_fired(run.clone())),
                    c,
                ))
        },
        ScheduleNote::Refused { why } => Callout::new(
            "schedule-refused",
            CalloutTone::Danger,
            "The instance refused that",
            why.clone(),
        )
        .size_class(c.size)
        .build(c.t),
    }
}

fn form(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let t = c.t;
    let draft = &s.schedule_draft;
    let sending = draft.sent || s.schedules.creating;
    vec![
        grouped::section_label(t, "schedule-form-heading", "New schedule"),
        TextFieldProps::new("schedule-name", "Name")
            .placeholder("Nightly dependency check")
            .view(t, &draft.name, |s: &mut PhoneState| {
                &mut s.schedule_draft.name
            }),
        runs::agents(
            c,
            s,
            "schedule",
            draft.agent.as_deref(),
            PhoneState::pick_schedule_agent,
        ),
        TextFieldProps::new("schedule-prompt", "Prompt")
            .placeholder("What should the agent do each time?")
            .view(t, &draft.prompt, |s: &mut PhoneState| {
                &mut s.schedule_draft.prompt
            }),
        TextFieldProps::new("schedule-cron", "Cadence")
            .placeholder("0 6 * * *")
            .hint("A cron expression in UTC: minute, hour, day, month, weekday.")
            .view(t, &draft.cron, |s: &mut PhoneState| {
                &mut s.schedule_draft.cron
            }),
        row()
            .key("schedule-form-actions")
            .w_full()
            .gap(t.layout.space.sm)
            .child(touch(
                ButtonProps::new("schedule-create", "Create schedule")
                    .size(control(c.size))
                    .kind(ButtonKind::Primary)
                    .busy(sending)
                    .disabled(sending)
                    .view(t, PhoneState::create_schedule),
                c,
            ))
            .child(touch(
                ButtonProps::new("schedule-close", "Close")
                    .size(control(c.size))
                    .kind(ButtonKind::Ghost)
                    .view(t, PhoneState::close_schedule_form),
                c,
            )),
    ]
}

pub fn page(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.schedules;
    let mut children = Vec::new();
    children.extend(model.note.as_ref().map(|n| note(c, n)));
    if s.schedule_draft.open {
        children.extend(form(c, s));
    } else {
        children.push(touch(
            ButtonProps::new("new-schedule", "New schedule")
                .size(control(c.size))
                .kind(ButtonKind::Secondary)
                .view(c.t, PhoneState::open_schedule_form),
            c,
        ));
    }
    let rows = model.rows.iter().map(|row| schedule_row(c, row)).collect();
    let empty = Empty {
        what: "schedules",
        title: "No schedules yet.",
        next: "A schedule starts a run on the cadence you set.",
        leading: None,
    };
    children.extend(carded(c, &model.phase, rows, &empty, &Screen::Schedules));
    grouped_page(c, s, "schedules", "Schedules", children)
}
