//! What the routine does: its name, its instructions in the kit's
//! multi-line field, and the agent and model it runs with.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::select::{SelectEvents, SelectProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::{AreaDraft, TextAreaProps, TextFieldProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography;

use super::{problem_line, problem_text, say};
use crate::scheduled::form::intent::{RoutineFormHost, RoutineFormIntent as I, dispatch};
use crate::scheduled::form::model::{FormPicker, RoutineForm};
use crate::scheduled::form::validate::{Found, RoutineFormField, pick as pick_problem};
use crate::scheduled::form::words::RoutineFormWords as W;

// Why: prompt rows the field opens at and grows to before it scrolls.
const PROMPT_ROWS: (usize, usize) = (4, 12);

type Entries = Vec<(String, String)>;

// Why: the routine stores an id; the person reads a name. The choices the
// host lends come first, then the routine's own pick when the host's list
// lacks it, so an edit never drops it unseen.
fn entries(mut all: Entries, chosen: Option<&str>) -> Entries {
    if let Some(id) = chosen.filter(|id| !all.iter().any(|(lent, _)| lent == id)) {
        all.push((id.to_owned(), id.to_owned()));
    }
    all
}

fn agent_entries(form: &RoutineForm) -> Entries {
    let lent = form
        .choices
        .agents
        .iter()
        .map(|a| (a.id.clone(), a.name.clone()))
        .collect();
    entries(lent, form.agent.as_deref())
}

fn model_entries(form: &RoutineForm) -> Entries {
    let lent = form
        .choices
        .models
        .iter()
        .map(|m| (m.clone(), m.clone()))
        .collect();
    entries(lent, form.model.as_deref())
}

fn options(default: &str, all: &[(String, String)]) -> Vec<String> {
    std::iter::once(default.to_owned())
        .chain(all.iter().map(|(_, name)| name.clone()))
        .collect()
}

fn pick(all: &[(String, String)], chosen: &str) -> Option<String> {
    all.iter()
        .find(|(_, name)| name == chosen)
        .map(|(id, _)| id.clone())
}

fn current(all: &[(String, String)], chosen: Option<&str>, default: &str) -> String {
    chosen
        .and_then(|id| all.iter().find(|(lent, _)| lent == id))
        .map_or_else(|| default.to_owned(), |(_, name)| name.clone())
}

// Why: at Compact a select's trigger is under a touch target, so the
// choices are chips there under the picker's name, the default first
// where there is one to fall back on.
fn chips<S: RoutineFormHost>(
    t: &Tokens,
    (key, label, default): (&str, &str, Option<&str>),
    (all, chosen): (Entries, Option<&str>),
    pick: fn(Option<String>) -> I,
) -> El {
    let all = default
        .map(|name| (None, name.to_owned()))
        .into_iter()
        .chain(all.into_iter().map(|(id, name)| (Some(id), name)));
    let choices = row()
        .key(format!("{key}-chips"))
        .role("radiogroup")
        .label(label.to_owned())
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(all.enumerate().map(|(i, (id, name))| {
            Chip::new(format!("{key}-{i}"), name)
                .size(ChipSize::Md)
                .size_class(SizeClass::Compact)
                .selected(id.as_deref() == chosen)
                .on_press(move |s: &mut S| dispatch(s, pick(id.clone())))
                .build(t)
        }));
    col()
        .key(format!("{key}-group"))
        .w_full()
        .child(
            typography::meta(t, SizeClass::Compact, label.to_owned())
                .key(format!("{key}-label"))
                .a11y_hidden(),
        )
        .child(choices)
}

fn agent<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    invalid: bool,
    layer: &mut Vec<El>,
) -> El {
    let l = form.locale;
    let all = agent_entries(form);
    let default = say(l, W::AgentDefault);
    SelectProps::new("routine-agent", say(l, W::Agent), options(default, &all))
        .current(Some(current(&all, form.agent.as_deref(), default)))
        .open(form.picker == Some(FormPicker::Agents))
        .disabled(form.saving)
        .invalid(invalid)
        .view(
            t,
            layer,
            SelectEvents {
                open: Box::new(|s: &mut S, open| dispatch(s, I::OpenAgents(open))),
                choose: Box::new(move |s: &mut S, chosen: &str| {
                    dispatch(s, I::PickAgent(pick(&all, chosen)));
                }),
            },
        )
}

fn model<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, layer: &mut Vec<El>) -> El {
    let l = form.locale;
    let all = model_entries(form);
    let default = say(l, W::ModelDefault);
    SelectProps::new("routine-model", say(l, W::Model), options(default, &all))
        .current(Some(current(&all, form.model.as_deref(), default)))
        .open(form.picker == Some(FormPicker::Models))
        .disabled(form.saving)
        .view(
            t,
            layer,
            SelectEvents {
                open: Box::new(|s: &mut S, open| dispatch(s, I::OpenModels(open))),
                choose: Box::new(move |s: &mut S, chosen: &str| {
                    dispatch(s, I::PickModel(pick(&all, chosen)));
                }),
            },
        )
}

fn prompt<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    size: SizeClass,
    found: &Found,
) -> El {
    let l = form.locale;
    let mut field = col()
        .key("routine-prompt-field")
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            text(say(l, W::Prompt))
                .key("routine-prompt-label")
                .font(t.kit.ty.ui_medium)
                .color(t.kit.c.text_base)
                .a11y_hidden(),
        )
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
    if let Some(problem) = pick_problem(found, RoutineFormField::Prompt) {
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
    (size, found): (SizeClass, &Found),
    layer: &mut Vec<El>,
) -> El {
    let l = form.locale;
    let name = TextFieldProps::new("routine-name", say(l, W::Name))
        .placeholder(say(l, W::NamePlaceholder))
        .error(pick_problem(found, RoutineFormField::Name).map(|p| problem_text(l, &p)))
        .disabled(form.saving)
        .view(t, &form.name, |s: &mut S| &mut s.routine_form().name);
    let agent_problem = pick_problem(found, RoutineFormField::Agent);
    let pickers = if size.is_compact() { col() } else { row() };
    let mut pickers = pickers
        .key("routine-pickers")
        .w_full()
        .gap(t.layout.space.sm)
        .child(if size.is_compact() {
            chips::<S>(
                t,
                (
                    "routine-agent",
                    say(l, W::Agent),
                    (!form.choices.agent_required).then(|| say(l, W::AgentDefault)),
                ),
                (agent_entries(form), form.agent.as_deref()),
                I::PickAgent,
            )
        } else {
            agent::<S>(t, form, agent_problem.is_some(), layer)
        })
        .child(if size.is_compact() {
            chips::<S>(
                t,
                (
                    "routine-model",
                    say(l, W::Model),
                    Some(say(l, W::ModelDefault)),
                ),
                (model_entries(form), form.model.as_deref()),
                I::PickModel,
            )
        } else {
            model::<S>(t, form, layer)
        });
    if let Some(problem) = agent_problem {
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
        .child(prompt::<S>(t, form, size, found))
        .child(pickers)
}
