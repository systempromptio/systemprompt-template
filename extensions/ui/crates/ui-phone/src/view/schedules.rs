//! The schedules destination on the grouped ground: what the last change
//! came to, the press that pushes the form that creates a schedule, and
//! each schedule as a row with its cadence in words and its agent (or why
//! it is paused, in words beside its mark) and next run, and a pause or
//! resume and a run-now under it, each in flight until the instance
//! answers. The form is [`new_schedule`], its own pushed page.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::grouped::{self, GroupedRow};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::states::{Empty, carded, grouped_page};
use super::{Ctx, control, runs, touch};
use crate::bind::cadence_words;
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

#[expect(
    clippy::branches_sharing_code,
    clippy::redundant_closure_for_method_calls,
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom; each branch builds its own button; reads as the clone it is"
)]
fn schedule_row(c: &Ctx<'_>, schedule: &ScheduleRow) -> El {
    let t = c.t;
    let when = match (&schedule.paused, schedule.next_at) {
        (Some(paused), _) => paused.clone(),
        (None, Some(next)) => format!("next run {}", absolute(next)),
        (None, None) => "no run planned".to_owned(),
    };
    let mut words = format!(
        "{}, runs {} {} ({}), {when}",
        schedule.name,
        schedule.agent,
        schedule.every.to_lowercase(),
        schedule.cadence
    );
    if let Some(last) = schedule.last_at {
        words.push_str(&format!(", last ran {}", absolute(last)));
    }
    let mut entry = GroupedRow::new(format!("schedule-{}", schedule.id), schedule.name.clone())
        .subtitle(schedule.paused.as_ref().map_or_else(
            || format!("{} · {}", schedule.every, schedule.agent),
            |paused| paused.clone(),
        ))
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
        ScheduleNote::Refused { why, .. } => Callout::new(
            "schedule-refused",
            CalloutTone::Danger,
            "The instance refused that",
            why.clone(),
        )
        .size_class(c.size)
        .build(c.t),
    }
}

// Why: the form's page; a refusal of the create is said over the draft it
// kept, and a saved one pops back to the list, which says so.
pub(super) fn new_schedule(c: &Ctx<'_>, s: &PhoneState) -> El {
    let t = c.t;
    let draft = &s.schedule_draft;
    let sending = draft.sent || s.schedules.creating;
    let mut children = Vec::new();
    if let Some(refused @ ScheduleNote::Refused { create: true, .. }) = &s.schedules.note {
        children.push(note(c, refused));
    }
    children.extend([
        TextFieldProps::new("schedule-name", "Name")
            .placeholder("Nightly dependency check")
            .view(t, &draft.name, |s: &mut PhoneState| {
                &mut s.schedule_draft.name
            }),
        grouped::section_label(t, "schedule-agent-heading", "Agent"),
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
            .hint(cadence_hint(&draft.cron.text))
            .view(t, &draft.cron, |s: &mut PhoneState| {
                &mut s.schedule_draft.cron
            }),
        touch(
            ButtonProps::new("schedule-create", "Create schedule")
                .size(control(c.size))
                .kind(ButtonKind::Primary)
                .busy(sending)
                .disabled(sending)
                .view(t, PhoneState::create_schedule),
            c,
        ),
    ]);
    grouped_page(c, s, "new-schedule", "New schedule", children)
}

// Why: the hint reads back what is typed in words, so the person sees the
// cadence they asked for before they create it.
fn cadence_hint(typed: &str) -> String {
    const HOW: &str = "A cron expression in UTC: minute, hour, day, month, weekday.";
    let typed = typed.trim();
    let every = cadence_words(typed);
    if typed.is_empty() || every == typed {
        HOW.to_owned()
    } else {
        format!("{every}. {HOW}")
    }
}

pub(super) fn page(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.schedules;
    let mut children = Vec::new();
    children.extend(model.note.as_ref().map(|n| note(c, n)));
    children.push(touch(
        ButtonProps::new("new-schedule", "New schedule")
            .size(control(c.size))
            .kind(ButtonKind::Secondary)
            .view(c.t, PhoneState::open_schedule_form),
        c,
    ));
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
