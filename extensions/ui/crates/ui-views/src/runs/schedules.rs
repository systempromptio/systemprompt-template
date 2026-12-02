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

use super::page::{Look, PageBody, PageWords, button, page, two_line};
use super::{ScheduleItem, ScheduleNote, SchedulesIntent, SchedulesModel, strings};

const WORDS: PageWords<'static> = PageWords {
    key: "schedules",
    title: strings::SCHEDULES,
    failed: strings::SCHEDULES_FAILED,
    empty: strings::SCHEDULES_EMPTY,
};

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

fn meta(item: &ScheduleItem) -> String {
    let mut parts = vec![item.agent.clone(), item.cadence.clone()];
    parts.push(
        item.paused
            .clone()
            .unwrap_or_else(|| strings::ACTIVE.to_owned()),
    );
    if let Some(at) = &item.next {
        parts.push(strings::next(at));
    }
    if let Some(ago) = item.last {
        parts.push(strings::last(ago));
    }
    parts.join(", ")
}

fn schedule<S: 'static>(
    t: &Tokens,
    item: &ScheduleItem,
    size: SizeClass,
    send: fn(&mut S, SchedulesIntent),
) -> El {
    let key = item.key.clone();
    let (toggle, intent) = if item.paused.is_some() {
        (strings::RESUME, SchedulesIntent::Resume(key.clone()))
    } else {
        (strings::PAUSE, SchedulesIntent::Pause(key.clone()))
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
        (&format!("schedule-run-{id}"), strings::RUN_NOW),
        now,
        size,
        move |state: &mut S| {
            send(state, SchedulesIntent::RunNow(key.clone()));
        },
    );
    let words = meta(item);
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

fn note(t: &Tokens, note: &ScheduleNote, size: SizeClass) -> El {
    let words = match note {
        ScheduleNote::Saved { name } => strings::saved(name),
        ScheduleNote::Fired { name } => strings::fired(name),
        ScheduleNote::Refused { cause } => strings::refused(cause),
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
        strings::CREATING
    } else {
        strings::CREATE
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
        ("schedule-close", strings::CLOSE),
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
    let send = fields.send;
    let creating = model.creating;
    let agents = row()
        .key("schedule-agents")
        .role("radiogroup")
        .label(strings::AGENT)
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
        .label(strings::NEW_SCHEDULE)
        .busy(creating)
        .w_full()
        .gap(s.sm)
        .child(
            TextFieldProps::new("schedule-name", strings::NAME)
                .disabled(creating)
                .view(t, fields.name, fields.name_lens),
        )
        .child(typography::meta(t, size, strings::AGENT).key("schedule-agent-label"))
        .child(agents)
        .child(
            TextFieldProps::new("schedule-prompt", strings::PROMPT)
                .disabled(creating)
                .view(t, fields.prompt, fields.prompt_lens),
        )
        .child(
            TextFieldProps::new("schedule-cron", strings::CRON)
                .hint(strings::CRON_HINT)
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
    let mut rows: Vec<El> = Vec::new();
    if let Some(last) = &model.note {
        rows.push(note(t, last, size));
    }
    if model.form_open {
        rows.push(form(t, model, fields, size));
    }
    rows.extend(
        model
            .schedules
            .iter()
            .map(|item| schedule(t, item, size, send)),
    );
    let new = (!model.form_open).then(|| {
        button(
            t,
            ("schedule-new", strings::NEW_SCHEDULE),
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
            strings::SCHEDULES_EMPTY,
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
    page(t, &WORDS, &model.load, size, held)
}
