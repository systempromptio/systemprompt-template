//! Schedules on the grouped ground: each schedule as a card with its name,
//! its cadence in words and its agent, the next run or why it is paused,
//! and Pause or Resume and Run now under it; then New schedule, which opens
//! the create form in place ([`form`]). A change is shown in flight until
//! the instance confirms it.

mod form;

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::theme::rune::{El, row};

use super::Ctx;
use super::nav::glyph_box;
use super::states::{Empty, grouped_page, listed};
use crate::clock::{absolute, relative};
use crate::model::{ListPhase, ScheduleRow};
use crate::route::Screen;
use crate::state::PhoneState;

fn when(c: &Ctx<'_>, item: &ScheduleRow) -> (Option<String>, String) {
    match (&item.paused, item.next_at) {
        (Some(why), _) => (Some("Paused".to_owned()), why.clone()),
        (None, Some(at)) => (
            Some(relative(c.now, at)),
            format!("next run {}", absolute(at)),
        ),
        (None, None) => (None, "no run is due".to_owned()),
    }
}

fn actions(c: &Ctx<'_>, item: &ScheduleRow) -> El {
    let t = c.t;
    let sp = &t.layout.space;
    let id = item.id.clone();
    let paused = item.paused.is_some();
    let (key, words) = if paused {
        (format!("resume-{id}"), "Resume")
    } else {
        (format!("pause-{id}"), "Pause")
    };
    let toggle = ButtonProps::new(key, words)
        .size(super::control(c.size))
        .kind(ButtonKind::Ghost)
        .busy(item.changing)
        .disabled(item.changing)
        .view(t, move |s: &mut PhoneState| {
            if paused {
                s.resume_schedule(id.clone());
            } else {
                s.pause_schedule(id.clone());
            }
        });
    let id = item.id.clone();
    let run_now = ButtonProps::new(format!("run-now-{id}"), "Run now")
        .size(super::control(c.size))
        .kind(ButtonKind::Ghost)
        .busy(item.changing)
        .disabled(item.changing)
        .view(t, move |s: &mut PhoneState| s.run_schedule(id.clone()));
    row()
        .key(format!("schedule-actions-{}", item.id))
        .w_full()
        .px(sp.md)
        .py(sp.xs)
        .gap(sp.sm)
        .center_y()
        .child(super::touch(toggle, c))
        .child(super::touch(run_now, c))
}

fn card(c: &Ctx<'_>, item: &ScheduleRow) -> El {
    let t = c.t;
    let (meta, next) = when(c, item);
    let words = format!(
        "{}, {}, runs {}, {next}",
        item.name, item.cadence, item.agent
    );
    let mut info = GroupedRow::new(format!("schedule-{}", item.id), item.name.clone())
        .subtitle(format!("{} · {}", item.cadence, item.agent))
        .leading(glyph_box(c, &glyphs::REFRESH))
        .label(words);
    if let Some(meta) = meta {
        info = info.meta(meta);
    }
    if item.paused.is_some() {
        info = info.trailing(grouped::mark(
            t,
            "paused",
            "Paused",
            Status::Warning.colors(t).solid,
            false,
        ));
    }
    GroupedCard::new(
        format!("schedule-card-{}", item.id),
        grouped::inset(t, Some(Avatar::default_side(t))),
    )
    .rows([info.build(t), actions(c, item)])
    .build(t)
}

pub fn list(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.schedules;
    let t = c.t;
    let mut children = Vec::new();
    if let Some(why) = &model.fault {
        children.push(
            Callout::new(
                "schedule-refused",
                CalloutTone::Danger,
                "The instance refused that",
                why.clone(),
            )
            .size_class(c.size)
            .build(t),
        );
    }
    if let Some(words) = &model.started {
        children.push(
            InlineNotice::new("schedule-started", words.clone())
                .size_class(c.size)
                .build(t),
        );
    }
    let cards = model.rows.iter().map(|item| card(c, item)).collect();
    let empty = Empty {
        what: "schedules",
        title: "No schedules yet.",
        next: "A schedule starts a run on its own, as often as you choose.",
        leading: Some(Avatar::default_side(t)),
    };
    children.extend(listed(c, &model.phase, cards, &empty, &Screen::Schedules));
    if !matches!(model.phase, ListPhase::Loading | ListPhase::Error { .. }) {
        children.extend(form::section(c, s));
    }
    grouped_page(c, s, "schedules-list", "Schedules", children)
}
