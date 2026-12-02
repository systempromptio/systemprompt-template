//! The schedules page: each schedule with its agent and cadence, whether
//! it is paused and why, when it runs next and last ran, and Pause or
//! Resume and Run now (busy while a change to it is in flight); what the
//! last change did in one line over the list; and New schedule, which opens
//! the form (name, agent, prompt, cadence) with Create busy while it is in
//! flight.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, row};
use systemprompt_ui_components::typography;

use systemprompt_ui_components::locale::Locale;

use super::page::{Look, PageBody, PageWords, button, page, two_line};
use super::strings::{self, RunWords as W, word};
use super::{ScheduleItem, ScheduleNote, SchedulesIntent, SchedulesModel};

/// The form's text fields, lent each frame, and where the page's presses go.
#[derive(Debug)]
pub struct ScheduleFields<'a, S> {
    pub name: &'a TextEdit,
    pub prompt: &'a TextEdit,
    pub cron: &'a TextEdit,
    pub name_lens: fn(&mut S) -> &mut TextEdit,
    pub prompt_lens: fn(&mut S) -> &mut TextEdit,
    pub cron_lens: fn(&mut S) -> &mut TextEdit,
    pub send: fn(&mut S, SchedulesIntent),
    pub retry: fn(&mut S),
}

fn meta(item: &ScheduleItem, l: Locale) -> String {
    let mut parts = vec![item.agent.clone(), item.cadence.clone()];
    parts.push(
        item.paused
            .clone()
            .unwrap_or_else(|| word(l, W::Active).to_owned()),
    );
    if let Some(at) = &item.next {
        parts.push(strings::next(l, at));
    }
    if let Some(ago) = item.last {
        parts.push(strings::last(l, ago));
    }
    parts.join(", ")
}

fn schedule<S: 'static>(
    t: &Tokens,
    item: &ScheduleItem,
    (size, l): (SizeClass, Locale),
    send: fn(&mut S, SchedulesIntent),
) -> El {
    let key = item.key.clone();
    let (toggle, intent) = if item.paused.is_some() {
        (word(l, W::Resume), SchedulesIntent::Resume(key.clone()))
    } else {
        (word(l, W::Pause), SchedulesIntent::Pause(key.clone()))
    };
    let look = Look {
        disabled: item.changing,
        ..Look::of(ButtonKind::Ghost)
    };
    let id = item.key.as_str();
    let toggle = button(
        t,
        (&format!("schedule-toggle-{id}"), toggle),
        look,
        size,
        move |state: &mut S| {
            send(state, intent.clone());
        },
    );
    let now = Look {
        busy: item.changing,
        ..Look::of(ButtonKind::Secondary)
    };
    let fire = button(
        t,
        (&format!("schedule-run-{id}"), word(l, W::RunNow)),
        now,
        size,
        move |state: &mut S| {
            send(state, SchedulesIntent::RunNow(key.clone()));
        },
    );
    let words = meta(item, l);
    col()
        .key(format!("schedule-{id}"))
        .role("group")
        .label(format!("{}, {words}", item.name))
        .busy(item.changing)
        .w_full()
        .child(two_line(
            t,
            &format!("schedule-row-{id}"),
            item.name.clone(),
            words,
            size,
        ))
        .child(
            row()
                .key("schedule-actions")
                .w_full()
                .gap(t.layout.space.xs)
                .justify_end()
                .child(toggle)
                .child(fire),
        )
}

fn note(t: &Tokens, note: &ScheduleNote, (size, l): (SizeClass, Locale)) -> El {
    let words = match note {
        ScheduleNote::Saved { name } => strings::named(l, W::Saved, name),
        ScheduleNote::Fired { name } => strings::named(l, W::Fired, name),
        ScheduleNote::Refused { cause } => strings::refused(l, cause),
    };
    InlineNotice::new("schedules-note", words)
        .size_class(size)
        .build(t)
        .live_region(LiveRegion::Polite)
}

fn form_actions<S: 'static>(
    t: &Tokens,
    model: &SchedulesModel,
    fields: &ScheduleFields<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let say = |key: W| word(l, key);
    let send = fields.send;
    let creating = model.creating;
    let ready = model.agent.is_some()
        && !fields.name.text.trim().is_empty()
        && !fields.prompt.text.trim().is_empty()
        && !fields.cron.text.trim().is_empty();
    let look = Look {
        kind: ButtonKind::Primary,
        disabled: !ready,
        busy: creating,
    };
    let label = if creating {
        say(W::Creating)
    } else {
        say(W::Create)
    };
    let create = button(
        t,
        ("schedule-create", label),
        look,
        size,
        move |state: &mut S| {
            send(state, SchedulesIntent::Create);
        },
    );
    let close = button(
        t,
        ("schedule-close", say(W::Close)),
        Look::of(ButtonKind::Ghost),
        size,
        move |state: &mut S| {
            send(state, SchedulesIntent::CloseForm);
        },
    );
    row()
        .key("schedule-form-actions")
        .w_full()
        .gap(t.layout.space.sm)
        .justify_end()
        .child(close)
        .child(create)
}

fn form<S: 'static>(
    t: &Tokens,
    model: &SchedulesModel,
    fields: &ScheduleFields<'_, S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let l = model.locale;
    let say = |key: W| word(l, key);
    let send = fields.send;
    let creating = model.creating;
    let agents = row()
        .key("schedule-agents")
        .role("radiogroup")
        .label(say(W::Agent))
        .w_full()
        .gap(s.xs)
        .flex_wrap()
        .children(model.agents.iter().enumerate().map(|(i, name)| {
            Chip::new(format!("schedule-agent-{i}"), name.clone())
                .size(ChipSize::Md)
                .size_class(size)
                .selected(model.agent == Some(i))
                .on_press(move |state: &mut S| send(state, SchedulesIntent::PickAgent(i)))
                .build(t)
        }));
    col()
        .key("schedule-form")
        .role("form")
        .label(say(W::NewSchedule))
        .busy(creating)
        .w_full()
        .gap(s.sm)
        .child(
            TextFieldProps::new("schedule-name", say(W::Name))
                .disabled(creating)
                .view(t, fields.name, fields.name_lens),
        )
        .child(typography::meta(t, size, say(W::Agent)).key("schedule-agent-label"))
        .child(agents)
        .child(
            TextFieldProps::new("schedule-prompt", say(W::Prompt))
                .disabled(creating)
                .view(t, fields.prompt, fields.prompt_lens),
        )
        .child(
            TextFieldProps::new("schedule-cron", say(W::Cron))
                .hint(say(W::CronHint))
                .disabled(creating)
                .view(t, fields.cron, fields.cron_lens),
        )
        .child(form_actions(t, model, fields, size))
}

pub fn schedules<S: 'static>(
    t: &Tokens,
    model: &SchedulesModel,
    fields: &ScheduleFields<'_, S>,
    size: SizeClass,
) -> El {
    let send = fields.send;
    let l = model.locale;
    let mut rows: Vec<El> = Vec::new();
    if let Some(last) = &model.note {
        rows.push(note(t, last, (size, l)));
    }
    if model.form_open {
        rows.push(form(t, model, fields, size));
    }
    rows.extend(
        model
            .schedules
            .iter()
            .map(|item| schedule(t, item, (size, l), send)),
    );
    let new = (!model.form_open).then(|| {
        button(
            t,
            ("schedule-new", word(l, W::NewSchedule)),
            Look::of(ButtonKind::Secondary),
            size,
            move |state: &mut S| {
                send(state, SchedulesIntent::OpenForm);
            },
        )
    });
    // Why: with no schedule and no form or note, the page's own empty line
    // says so; a note or the form alone is not a list.
    let rows = if model.schedules.is_empty() && !rows.is_empty() {
        let mut with_empty = rows;
        with_empty.push(crate::governance::muted_line(
            t,
            "schedules-empty",
            word(l, W::SchedulesEmpty),
            size,
        ));
        with_empty
    } else {
        rows
    };
    let held = PageBody {
        trailing: new,
        retry: fields.retry,
        rows,
    };
    let words = PageWords::of(
        "schedules",
        (W::Schedules, W::SchedulesFailed, W::SchedulesEmpty),
        l,
    );
    page(t, &words, &model.load, size, held)
}
