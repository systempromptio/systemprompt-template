//! What the routine does: its name, its instructions in the kit's
//! multi-line field, and the agent and model it runs with.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::select::{SelectEvents, SelectProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::{AreaDraft, TextAreaProps, TextFieldProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::{problem_line, problem_text, say};
use crate::scheduled::form::intent::{RoutineFormHost, RoutineFormIntent as I, dispatch};
use crate::scheduled::form::model::{FormPicker, RoutineForm};
use crate::scheduled::form::validate::{RoutineFormField, shown};
use crate::scheduled::form::words::RoutineFormWords as W;

// Why: prompt rows the field opens at and grows to before it scrolls.
const PROMPT_ROWS: (usize, usize) = (4, 12);

fn options(default: &str, names: &[String]) -> Vec<String> {
    std::iter::once(default.to_owned())
        .chain(names.iter().cloned())
        .collect()
}

fn pick(names: &[String], chosen: &str) -> Option<usize> {
    names.iter().position(|n| n == chosen)
}

// Why: at Compact a select's trigger is under a touch target, so the
// choices are chips there, the default first.
fn chips<S: RoutineFormHost>(
    t: &Tokens,
    (key, label, default): (&str, &str, &str),
    (names, chosen): (&[String], Option<usize>),
    pick: fn(Option<usize>) -> I,
) -> El {
    let all = options(default, names);
    row()
        .key(format!("{key}-chips"))
        .role("radiogroup")
        .label(label.to_owned())
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(all.into_iter().enumerate().map(|(i, name)| {
            let at = i.checked_sub(1);
            Chip::new(format!("{key}-{i}"), name)
                .size(ChipSize::Md)
                .size_class(SizeClass::Compact)
                .selected(chosen == at)
                .on_press(move |s: &mut S| dispatch(s, pick(at)))
                .build(t)
        }))
}

fn agent<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, layer: &mut Vec<El>) -> El {
    let l = form.locale;
    let names: Vec<String> = form.choices.agents.iter().map(|a| a.name.clone()).collect();
    let current = form
        .agent
        .and_then(|i| names.get(i).cloned())
        .unwrap_or_else(|| say(l, W::AgentDefault).to_owned());
    let invalid = shown(form, RoutineFormField::Agent).is_some();
    SelectProps::new(
        "routine-agent",
        say(l, W::Agent),
        options(say(l, W::AgentDefault), &names),
    )
    .current(Some(current))
    .open(form.picker == Some(FormPicker::Agents))
    .disabled(form.saving)
    .invalid(invalid)
    .view(
        t,
        layer,
        SelectEvents {
            open: Box::new(|s: &mut S, open| dispatch(s, I::OpenAgents(open))),
            choose: Box::new(move |s: &mut S, chosen: &str| {
                dispatch(s, I::PickAgent(pick(&names, chosen)));
            }),
        },
    )
}

fn model<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, layer: &mut Vec<El>) -> El {
    let l = form.locale;
    let names = form.choices.models.clone();
    let current = form
        .model
        .and_then(|i| names.get(i).cloned())
        .unwrap_or_else(|| say(l, W::ModelDefault).to_owned());
    SelectProps::new(
        "routine-model",
        say(l, W::Model),
        options(say(l, W::ModelDefault), &names),
    )
    .current(Some(current))
    .open(form.picker == Some(FormPicker::Models))
    .disabled(form.saving)
    .view(
        t,
        layer,
        SelectEvents {
            open: Box::new(|s: &mut S, open| dispatch(s, I::OpenModels(open))),
            choose: Box::new(move |s: &mut S, chosen: &str| {
                dispatch(s, I::PickModel(pick(&names, chosen)));
            }),
        },
    )
}

fn prompt<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    let l = form.locale;
    let mut field = col()
        .key("routine-prompt-field")
        .w_full()
        .gap(t.layout.space.xs)
        .child(typography::meta(t, size, say(l, W::Prompt)).key("routine-prompt-label"))
        .child(
            TextAreaProps::new("routine-prompt", say(l, W::Prompt))
                .placeholder(say(l, W::PromptPlaceholder))
                .grow(PROMPT_ROWS.0, PROMPT_ROWS.1)
                .view_with(
                    t,
                    &t.kit,
                    AreaDraft::new::<S>(&form.prompt, |s: &mut S| &mut s.routine_form().prompt),
                    |area| area,
                ),
        );
    if let Some(problem) = shown(form, RoutineFormField::Prompt) {
        field = field.child(problem_line(
            t,
            "routine-prompt",
            problem_text(l, &problem),
            size,
        ));
    }
    field
}

pub(super) fn what<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let l = form.locale;
    let name = TextFieldProps::new("routine-name", say(l, W::Name))
        .placeholder(say(l, W::NamePlaceholder))
        .error(shown(form, RoutineFormField::Name).map(|p| problem_text(l, &p)))
        .disabled(form.saving)
        .view(t, &form.name, |s: &mut S| &mut s.routine_form().name);
    let pickers = if size.is_compact() { col() } else { row() };
    let mut pickers = pickers
        .key("routine-pickers")
        .w_full()
        .gap(t.layout.space.sm)
        .child(if size.is_compact() {
            let names: Vec<String> = form.choices.agents.iter().map(|a| a.name.clone()).collect();
            chips::<S>(
                t,
                ("routine-agent", say(l, W::Agent), say(l, W::AgentDefault)),
                (&names, form.agent),
                I::PickAgent,
            )
        } else {
            agent::<S>(t, form, layer)
        })
        .child(if size.is_compact() {
            let names = &form.choices.models;
            chips::<S>(
                t,
                ("routine-model", say(l, W::Model), say(l, W::ModelDefault)),
                (names, form.model),
                I::PickModel,
            )
        } else {
            model::<S>(t, form, layer)
        });
    if let Some(problem) = shown(form, RoutineFormField::Agent) {
        pickers = pickers.child(problem_line(
            t,
            "routine-agent",
            problem_text(l, &problem),
            size,
        ));
    }
    col()
        .key("routine-what")
        .w_full()
        .gap(t.layout.space.sm)
        .child(name)
        .child(prompt::<S>(t, form, size))
        .child(pickers)
}
