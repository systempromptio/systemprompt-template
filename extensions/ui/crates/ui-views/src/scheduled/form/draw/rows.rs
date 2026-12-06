//! The routine's connectors and the secrets it gets as variables: each a
//! row of fields with the secret it uses picked from the person's
//! credentials, a way to remove it, and one to add another under the most
//! the host takes.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::options::{ow, problem_under, send};
use super::{At, button, field_section};
use crate::scheduled::form::intent::RoutineFormHost;
use crate::scheduled::form::model::RoutineForm;
use crate::scheduled::form::options_intent::OptionIntent as O;
use crate::scheduled::form::options_validate::OptionField;
use crate::scheduled::form::options_words::OptionWords as Ow;

type Pick = fn(usize, Option<String>) -> O;

// Why: the secret a row uses, one chip per credential the person holds;
// with none held the row says where one is made.
pub(super) fn secrets<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    (key, size): (&str, SizeClass),
    (chosen, at, pick): (Option<&str>, usize, Pick),
) -> El {
    let l: Locale = form.locale;
    let held = &form.choices.options.secrets;
    if held.is_empty() {
        return typography::caption(t, size, ow(l, Ow::NoSecrets).to_owned())
            .key(format!("{key}-none"));
    }
    let mut chips = row()
        .key(format!("{key}-secrets"))
        .role("radiogroup")
        .label(ow(l, Ow::ConnectorSecret).to_owned())
        .gap(t.layout.space.xs);
    for (i, name) in held.iter().enumerate() {
        let on = chosen == Some(name.as_str());
        let next = (!on).then(|| name.clone());
        chips = chips.child(
            Chip::new(format!("{key}-secret-{i}"), name.clone())
                .size(ChipSize::Md)
                .size_class(size)
                .selected(on)
                .on_press(send::<S>(pick(at, next)))
                .build(t),
        );
    }
    chips
}

fn connector<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    (i, size): (usize, SizeClass),
) -> El {
    let l = form.locale;
    let r = &form.options.connectors[i];
    let key = format!("routine-connector-{i}");
    let fields = if size.is_compact() { col() } else { row() };
    let fields = fields
        .key(format!("{key}-fields"))
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            TextFieldProps::new(format!("{key}-name"), ow(l, Ow::ConnectorName))
                .disabled(form.saving)
                .view(t, &r.name, move |s: &mut S| {
                    &mut s.routine_form().options.connectors[i].name
                })
                .grow(1.0),
        )
        .child(
            TextFieldProps::new(format!("{key}-url"), ow(l, Ow::ConnectorUrl))
                .disabled(form.saving)
                .view(t, &r.url, move |s: &mut S| {
                    &mut s.routine_form().options.connectors[i].url
                })
                .grow(1.0),
        )
        .child(
            TextFieldProps::new(format!("{key}-header"), ow(l, Ow::ConnectorHeader))
                .disabled(form.saving || r.url.text.trim().is_empty())
                .view(t, &r.header, move |s: &mut S| {
                    &mut s.routine_form().options.connectors[i].header
                })
                .grow(1.0),
        );
    let remove = button(
        t,
        (
            &format!("{key}-remove"),
            ow(l, Ow::Remove),
            ButtonKind::Ghost,
        ),
        (form.saving, false, size),
        send::<S>(O::RemoveConnector(i)),
    );
    col()
        .key(key.clone())
        .role("group")
        .w_full()
        .gap(t.layout.space.xs)
        .child(fields)
        .child(secrets::<S>(
            t,
            form,
            (&key, size),
            (r.credential.as_deref(), i, O::ConnectorSecret),
        ))
        .child(remove)
}

fn variable<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    (i, size): (usize, SizeClass),
) -> El {
    let l = form.locale;
    let r = &form.options.variables[i];
    let key = format!("routine-variable-{i}");
    let remove = button(
        t,
        (
            &format!("{key}-remove"),
            ow(l, Ow::Remove),
            ButtonKind::Ghost,
        ),
        (form.saving, false, size),
        send::<S>(O::RemoveVariable(i)),
    );
    col()
        .key(key.clone())
        .role("group")
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            TextFieldProps::new(format!("{key}-name"), ow(l, Ow::VariableName))
                .placeholder("API_TOKEN")
                .disabled(form.saving)
                .view(t, &r.name, move |s: &mut S| {
                    &mut s.routine_form().options.variables[i].name
                }),
        )
        .child(secrets::<S>(
            t,
            form,
            (&key, size),
            (r.credential.as_deref(), i, O::VariableSecret),
        ))
        .child(remove)
}

fn list(
    t: &Tokens,
    form: &RoutineForm,
    (key, title, help, empty): (&str, Ow, Ow, Ow),
    (rows, add, size): (Vec<El>, El, SizeClass),
) -> El {
    let l = form.locale;
    let none = rows.is_empty();
    let mut part = field_section(t, key, ow(l, title)).child(
        typography::caption(t, size, ow(l, help).to_owned()).key(format!("routine-{key}-help")),
    );
    if none {
        part = part.child(
            typography::caption(t, size, ow(l, empty).to_owned())
                .key(format!("routine-{key}-empty")),
        );
    }
    part.children(rows).child(add)
}

fn add_button<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    (key, word, len, max): (&str, Ow, usize, usize),
    intent: O,
    size: SizeClass,
) -> El {
    let full = max > 0 && len >= max;
    button(
        t,
        (key, ow(form.locale, word), ButtonKind::Secondary),
        (form.saving || full, false, size),
        send::<S>(intent),
    )
}

pub(super) fn connectors<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> El {
    let (size, found) = at;
    let o = &form.options;
    let rows = (0..o.connectors.len())
        .map(|i| connector::<S>(t, form, (i, size)))
        .collect();
    let max = form.choices.options.connectors_max;
    let add = add_button::<S>(
        t,
        form,
        (
            "routine-connectors-add",
            Ow::AddConnector,
            o.connectors.len(),
            max,
        ),
        O::AddConnector,
        size,
    );
    list(
        t,
        form,
        (
            "connectors",
            Ow::Connectors,
            Ow::ConnectorsHelp,
            Ow::ConnectorsEmpty,
        ),
        (rows, add, size),
    )
    .children(problem_under(
        t,
        form,
        (found, OptionField::Connectors, "routine-connectors"),
        size,
    ))
}

pub(super) fn variables<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> El {
    let (size, found) = at;
    let o = &form.options;
    let rows = (0..o.variables.len())
        .map(|i| variable::<S>(t, form, (i, size)))
        .collect();
    let max = form.choices.options.variables_max;
    let add = add_button::<S>(
        t,
        form,
        (
            "routine-variables-add",
            Ow::AddVariable,
            o.variables.len(),
            max,
        ),
        O::AddVariable,
        size,
    );
    list(
        t,
        form,
        (
            "variables",
            Ow::Variables,
            Ow::VariablesHelp,
            Ow::VariablesEmpty,
        ),
        (rows, add, size),
    )
    .children(problem_under(
        t,
        form,
        (found, OptionField::Variables, "routine-variables"),
        size,
    ))
}
