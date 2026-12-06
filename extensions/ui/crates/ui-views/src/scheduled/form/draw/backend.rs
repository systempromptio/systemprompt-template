//! The fields a backend declares, drawn from data: each shown section
//! under its own title, a text field typed, a choice as chips with the reason
//! a choice cannot be taken, a switch as a switch row, a secret picked from
//! the person's credentials. Labels, help and section names are the
//! backend's own words, as it declares them.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::options::{ow, problem_under, send};
use super::{At, field_section};
use crate::scheduled::form::fields::{
    BackendField, FieldKind, FieldValue, FieldValues, sections, text_of, value_of,
};
use crate::scheduled::form::intent::RoutineFormHost;
use crate::scheduled::form::model::RoutineForm;
use crate::scheduled::form::options_intent::OptionIntent as O;
use crate::scheduled::form::options_validate::OptionField;
use crate::scheduled::form::options_words::OptionWords as Ow;
use crate::scheduled::form::validate::Found;

// Why: one chip per value, the chosen one selected; a press sets the
// field to that value.
fn chips<S: RoutineFormHost>(
    t: &Tokens,
    field: &BackendField,
    (key, chosen, size): (&str, &str, SizeClass),
    values: Vec<(String, String)>,
) -> El {
    let mut chips = row()
        .key(format!("{key}-chips"))
        .role("radiogroup")
        .label(field.label.clone())
        .gap(t.layout.space.xs);
    for (i, (value, label)) in values.into_iter().enumerate() {
        let set = O::SetField(field.key.clone(), FieldValue::Text(value.clone()));
        chips = chips.child(
            Chip::new(format!("{key}-{i}"), label)
                .size(ChipSize::Md)
                .size_class(size)
                .selected(value == chosen)
                .on_press(send::<S>(set))
                .build(t),
        );
    }
    chips
}

fn choice<S: RoutineFormHost>(t: &Tokens, field: &BackendField, at: (&str, &str, SizeClass)) -> El {
    let (key, _, size) = at;
    let values = field
        .choices
        .iter()
        .map(|c| (c.value.clone(), c.label.clone()))
        .collect();
    let why = field.choices.iter().enumerate().filter_map(|(i, c)| {
        c.unavailable.as_ref().map(|reason| {
            typography::caption(t, size, format!("{}: {reason}", c.label))
                .key(format!("{key}-{i}-why"))
        })
    });
    col()
        .key(format!("{key}-choice"))
        .w_full()
        .gap(t.layout.space.xs)
        .child(chips::<S>(t, field, at, values))
        .children(why)
}

fn secret<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    field: &BackendField,
    at: (&str, &str, SizeClass),
) -> El {
    let (key, _, size) = at;
    let held = &form.choices.options.secrets;
    if held.is_empty() {
        return typography::caption(t, size, ow(form.locale, Ow::NoSecrets).to_owned())
            .key(format!("{key}-none"));
    }
    let values = held.iter().map(|n| (n.clone(), n.clone())).collect();
    chips::<S>(t, field, at, values)
}

fn text<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    field: &BackendField,
    (key, value): (&str, &str),
) -> El {
    let name = field.key.clone();
    let blank = TextEdit::new(value);
    let edit = form.options.texts.get(&field.key).unwrap_or(&blank);
    let mut props = TextFieldProps::new(key.to_owned(), field.label.clone()).disabled(form.saving);
    if let Some(help) = &field.help {
        props = props.hint(help.clone());
    }
    props.view(t, edit, move |s: &mut S| {
        s.routine_form()
            .options
            .texts
            .entry(name.clone())
            .or_default()
    })
}

fn one<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    values: &FieldValues,
    (i, at): (usize, At<'_>),
) -> El {
    let (size, found): (SizeClass, &Found) = at;
    let field = &form.choices.options.fields[i];
    let key = format!("routine-field-{i}");
    let value = value_of(field, values);
    let shown = text_of(value).to_owned();
    let control = match field.kind {
        FieldKind::Text => text::<S>(t, form, field, (&key, &shown)),
        FieldKind::Select => choice::<S>(t, field, (&key, &shown, size)),
        FieldKind::Secret => secret::<S>(t, form, field, (&key, &shown, size)),
        FieldKind::Toggle => {
            let on = value == Some(&FieldValue::On(true));
            let mut props =
                SwitchProps::new(key.clone(), field.label.clone(), on).disabled(form.saving);
            if let Some(help) = &field.help {
                props = props.description(help.clone());
            }
            props.row(t, size, send::<S>(O::ToggleField(field.key.clone())))
        },
    };
    let mut part = col()
        .key(format!("{key}-group"))
        .w_full()
        .gap(t.layout.space.xs);
    if matches!(field.kind, FieldKind::Select | FieldKind::Secret) {
        part = part
            .child(typography::caption(t, size, field.label.clone()).key(format!("{key}-label")));
        if let Some(help) = &field.help {
            part = part
                .child(control)
                .child(typography::caption(t, size, help.clone()).key(format!("{key}-help")));
        } else {
            part = part.child(control);
        }
    } else {
        part = part.child(control);
    }
    part.children(problem_under(
        t,
        form,
        (found, OptionField::Backend(i), &key),
        size,
    ))
}

// Why: every shown section of the backend's fields, in declared order; a
// field its `when` hides is not drawn.
pub(super) fn fields<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> Vec<El> {
    let lent = &form.choices.options.fields;
    let values = form.options.draft(form.location, lent).values;
    sections(lent, &values)
        .into_iter()
        .enumerate()
        .map(|(n, (title, at_fields))| {
            let mut part = field_section(t, &format!("backend-{n}"), title);
            for i in at_fields {
                part = part.child(one::<S>(t, form, &values, (i, at)));
            }
            part
        })
        .collect()
}
