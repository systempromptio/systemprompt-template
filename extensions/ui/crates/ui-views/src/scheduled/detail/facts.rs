//! The detail's facts: the schedule in words and its zone, the next run and
//! where the task runs, the prompt, agent, model and the credentials it
//! uses, and the switch that turns it on or off.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::page::section_card;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::conversation::naming::agent_display;

use crate::scheduled::list::{last_words, next_words};
use crate::scheduled::model::{RoutineState, ScheduledDetail};
use crate::scheduled::strings::{ScheduledWords as W, one, place_key, schedule_words, word};
use crate::scheduled::{Dispatch, ScheduledIntent};

pub const ENABLED_SWITCH_KEY: &str = "scheduled-enabled";

type Cx = (SizeClass, Locale);

// Why: a fact the host has no value for is left out, not drawn as a
// label over nothing.
fn fact(t: &Tokens, key: &str, (label, value): (&str, String), size: SizeClass) -> Option<El> {
    if value.trim().is_empty() {
        return None;
    }
    let drawn = col()
        .key(format!("scheduled-fact-{key}"))
        .role("group")
        .label(format!("{label}: {value}"))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, label).a11y_hidden())
        .child(
            typography::body(t, size, value)
                .wrap()
                .w_full()
                .a11y_hidden(),
        );
    Some(drawn)
}

pub(crate) fn enabled<S: 'static>(
    t: &Tokens,
    model: &ScheduledDetail,
    (size, l): Cx,
    send: Dispatch<S>,
) -> El {
    let r = &model.routine;
    let on = r.state == RoutineState::Active;
    let id = r.id.clone();
    SwitchProps::new(ENABLED_SWITCH_KEY, word(l, W::Enabled), on)
        .description(word(l, W::EnabledHint))
        .disabled(model.busy || matches!(r.state, RoutineState::Finished | RoutineState::Error))
        .row(t, size, move |s: &mut S| {
            send(s, ScheduledIntent::ToggleEnabled(id.clone()));
        })
}

pub(crate) fn facts(t: &Tokens, model: &ScheduledDetail, (size, l): Cx) -> El {
    let r = &model.routine;
    let credentials = if model.credentials.is_empty() {
        word(l, W::NoCredentials).to_owned()
    } else {
        model.credentials.join(", ")
    };
    let schedule = schedule_words(l, r.schedule.as_ref());
    let next = one(l, W::NextRun, ("when", &next_words(r, l)));
    let place = one(l, W::RunsOn, ("place", word(l, place_key(r.place))));
    // Why: the facts read as one group on a raised card, as every page's
    // sections do, rather than loose lines on the page ground.
    let facts = col()
        .key("scheduled-facts")
        .w_full()
        .gap(t.layout.space.md)
        .children(fact(
            t,
            "schedule",
            (
                word(l, W::Schedule),
                format!("{schedule}. {next}. {place}."),
            ),
            size,
        ))
        .children(fact(
            t,
            "last",
            (word(l, W::ColLast), last_words(r, l)),
            size,
        ))
        .children(fact(
            t,
            "prompt",
            (word(l, W::Prompt), model.prompt.clone()),
            size,
        ))
        .children(fact(
            t,
            "agent",
            (word(l, W::Agent), agent_display(&model.agent)),
            size,
        ))
        .children(fact(
            t,
            "model",
            (word(l, W::Model), model.model.clone()),
            size,
        ))
        .children(fact(
            t,
            "credentials",
            (word(l, W::Credentials), credentials),
            size,
        ));
    section_card(t, "scheduled-facts", (None, None), vec![facts])
}
