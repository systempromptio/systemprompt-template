//! An inline form: each field as the kit's control, its value from the
//! section's draft, and a submit button whose words follow the submission.
//! A select is a row of choices in place, since a transcript row has no
//! overlay layer for a listbox.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::artifact::{
    Artifact, ArtifactIntent, ArtifactSay, Field, FieldControl, Submit, Value,
};

use super::host::{ArtifactEdits, InlineHost};
use super::keys::{field_key, part_key};
use super::{convert, look_key};

// Why: the mark after a required field's label, as the kit's forms show it.
const REQUIRED_MARK: &str = " *";

pub(super) fn form<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, edits): (&Artifact, &str, &ArtifactEdits),
    (fields, submit_label): (&[Field], Option<&str>),
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let look = &art.look;
    let sending = look.submit == Submit::Sending;
    let mut out = col()
        .key(part_key(base, "body"))
        .role("form")
        .label(art.title.clone())
        .busy(sending)
        .w_full()
        .gap(s.md);
    for f in fields {
        let value = look.draft.iter().find(|(k, _)| *k == f.key).map(|(_, v)| v);
        let at = Place {
            art,
            base,
            edits,
            sending,
        };
        out = out.child(field(t, (locale, size), at, (f, value), host));
    }
    let label = match look.submit {
        Submit::Sending => ArtifactSay::Sending.text(locale).to_owned(),
        Submit::Sent => ArtifactSay::Sent.text(locale).to_owned(),
        Submit::Idle | Submit::Failed => submit_label.map_or_else(
            || ArtifactSay::Submit.text(locale).to_owned(),
            str::to_owned,
        ),
    };
    let id = art.id.clone();
    let button = ButtonProps::new(part_key(base, "submit"), label)
        .kind(ButtonKind::Primary)
        .disabled(sending)
        .view(t, move |state: &mut S| {
            host.go(state, ArtifactIntent::Submit(id.clone()));
        });
    out = out.child(row().w_full().child(button));
    if look.submit == Submit::Failed {
        let said = ArtifactSay::NotSent.text(locale);
        out = out.child(
            typography::meta(t, size, said)
                .key(part_key(base, "problem"))
                .role("alert")
                .label(said),
        );
    }
    out
}

#[derive(Clone, Copy)]
struct Place<'a> {
    art: &'a Artifact,
    base: &'a str,
    edits: &'a ArtifactEdits,
    sending: bool,
}

fn field<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    at: Place<'_>,
    (f, value): (&Field, Option<&Value>),
    host: InlineHost<S>,
) -> El {
    let key = field_key(at.base, &f.key);
    let label = if f.required {
        format!("{}{REQUIRED_MARK}", f.label)
    } else {
        f.label.clone()
    };
    let id = at.art.id.clone();
    let name = f.key.clone();
    match &f.control {
        FieldControl::Checkbox => {
            let checked = matches!(value, Some(Value::Bool(true)));
            let hit = crate::look::hit(t, size);
            CheckboxProps::new(key, label, checked)
                .view(t, move |state: &mut S| {
                    let value = Value::Bool(!checked);
                    host.go(
                        state,
                        ArtifactIntent::SetField {
                            id: id.clone(),
                            key: name.clone(),
                            value,
                        },
                    );
                })
                .min_h(hit)
        },
        FieldControl::Select { options } => select(
            t,
            size,
            (id, name, key, label),
            (options.as_slice(), value),
            host,
        ),
        FieldControl::Text | FieldControl::Multiline | FieldControl::Number => {
            let slot = look_key(&at.art.id, &format!("field-{}", f.key));
            let edit =
                at.edits.get(&slot).cloned().unwrap_or_else(|| {
                    TextEdit::new(value.map(convert::typed).unwrap_or_default())
                });
            let number = matches!(f.control, FieldControl::Number);
            let missing = f.required && value.is_none_or(|v| convert::typed(v).trim().is_empty());
            let mut props = TextFieldProps::new(key, label)
                .placeholder(f.placeholder.clone().unwrap_or_default())
                .disabled(at.sending);
            if missing {
                props = props.hint(ArtifactSay::Required.text(locale));
            }
            let (lens, heard) = (slot.clone(), slot);
            props.view_with(
                t,
                &edit,
                move |state: &mut S| host.edit(state, &lens),
                move |input| {
                    input.on_change(move |state: &mut S, _| {
                        let raw = host.text(state, &heard);
                        let value = typed_value(&raw, number);
                        host.go(
                            state,
                            ArtifactIntent::SetField {
                                id: id.clone(),
                                key: name.clone(),
                                value,
                            },
                        );
                    })
                },
            )
        },
    }
}

// Why: a number field's text that does not read as a figure stays text, so
// the agent sees what the person typed.
fn typed_value(raw: &str, number: bool) -> Value {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Value::Empty;
    }
    if number && let Ok(n) = trimmed.parse::<f64>() {
        return Value::Number(n);
    }
    Value::Text(raw.to_owned())
}

fn select<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    (id, name, key, label): (
        systemprompt_ui_sections::row::RowRef,
        String,
        String,
        String,
    ),
    (options, value): (&[String], Option<&Value>),
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let mut choices = row()
        .key(format!("{key}-choices"))
        .w_full()
        .gap(s.xs)
        .flex_wrap();
    for (i, option) in options.iter().enumerate() {
        let picked = matches!(value, Some(Value::Text(v)) if v == option);
        let (id, name, option) = (id.clone(), name.clone(), option.clone());
        choices = choices.child(
            Chip::new(format!("{key}-{i}"), option.clone())
                .selected(picked)
                .size_class(size)
                .on_press(move |state: &mut S| {
                    let value = Value::Text(option.clone());
                    let intent = ArtifactIntent::SetField {
                        id: id.clone(),
                        key: name.clone(),
                        value,
                    };
                    host.go(state, intent);
                })
                .build(t),
        );
    }
    col()
        .key(key)
        .role("radiogroup")
        .label(label.clone())
        .w_full()
        .gap(s.xxs)
        .child(typography::meta(t, size, label).a11y_hidden())
        .child(choices)
}
