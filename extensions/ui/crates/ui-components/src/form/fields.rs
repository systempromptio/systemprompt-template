//! One form field as the kit's control: its label with the required mark,
//! its value from the draft, and the error the last submit found under it.

use crate::checkbox::CheckboxProps;
use crate::feedback::Tone;
use crate::select::{SelectEvents, SelectProps};
use crate::size_class::SizeClass;
use crate::text_field::{AreaDraft, TextAreaProps, TextFieldProps};
use crate::theme::Tokens;
use crate::theme::rune::{El, TextEdit, col, text};
use crate::theme::rune_kit::Field;
use crate::typography::TextRole;

use super::{Access, FieldKind, FieldValue, FormField, OnChange};

// Why: the mark after a required field's label, as forms everywhere show it.
const REQUIRED_MARK: &str = " *";
// Why: a multi-line answer opens a few lines tall and grows with its text
// to a bound, then scrolls, as the kit's other text areas do.
const MULTILINE_ROWS: (usize, usize) = (3, 8);

pub(super) struct Parts<'a, S> {
    pub form: &'a str,
    pub draft: &'a super::FormDraft,
    pub access: Access<S>,
    pub change: Option<OnChange<S>>,
}

#[must_use]
pub(super) fn label(field: &FormField) -> String {
    if field.required {
        format!("{}{REQUIRED_MARK}", field.label)
    } else {
        field.label.clone()
    }
}

pub(super) fn field<S: 'static>(
    t: &Tokens,
    field: &FormField,
    parts: Parts<'_, S>,
    layer: &mut Vec<El>,
) -> El {
    let Parts {
        form,
        draft,
        access,
        change,
    } = parts;
    let key = format!("{form}-{}", field.key);
    let error = draft.error(&field.key).map(str::to_owned);
    let disabled = draft.submitting();
    let blank = TextEdit::default();
    let edit = draft.edit(&field.key).unwrap_or(&blank);
    let placeholder = field.placeholder.clone().unwrap_or_default();
    let name = field.key.clone();
    match &field.kind {
        FieldKind::Text | FieldKind::Number => TextFieldProps::new(key, label(field))
            .placeholder(placeholder)
            .error(error)
            .disabled(disabled)
            .view(t, edit, move |s: &mut S| access(s).edit_mut(&name)),
        FieldKind::Multiline => {
            let described = error.clone();
            let draft = AreaDraft::new(edit, move |s: &mut S| access(s).edit_mut(&name));
            let area = TextAreaProps::new(format!("{key}-input"), label(field))
                .placeholder(placeholder)
                .grow(MULTILINE_ROWS.0, MULTILINE_ROWS.1)
                .invalid(error.is_some())
                .view_with(t, &t.kit, draft, |area| {
                    let area = area.disabled(disabled).invalid(described.is_some());
                    match described {
                        Some(words) => area.description(words),
                        None => area,
                    }
                });
            let mut shell = Field::new().label(label(field)).control(area);
            if let Some(words) = &error {
                shell = shell.suffix(words.clone());
            }
            shell.build(&t.kit).key(key)
        },
        FieldKind::Select { options } => {
            let (opened, chosen) = (name.clone(), name);
            let heard = change.clone();
            let events = SelectEvents {
                open: Box::new(move |s: &mut S, open| access(s).set_open(&opened, open)),
                choose: Box::new(move |s: &mut S, value: &str| {
                    access(s).set_choice(&chosen, value);
                    if let Some(heard) = &heard {
                        heard(s, &chosen, FieldValue::Text(value.to_owned()));
                    }
                }),
            };
            let select = SelectProps::new(key.clone(), label(field), options.clone())
                .current(draft.choice(&field.key).map(str::to_owned))
                .placeholder(placeholder)
                .open(draft.is_open(&field.key))
                .invalid(error.is_some())
                .disabled(disabled)
                .view(t, layer, events);
            with_error(t, &key, select, error)
        },
        FieldKind::Checkbox => {
            let heard = change;
            let toggle = move |s: &mut S| {
                let on = access(s).toggle(&name);
                if let Some(heard) = &heard {
                    heard(s, &name, FieldValue::Bool(on));
                }
            };
            let check = CheckboxProps::new(key.clone(), label(field), draft.checked(&field.key))
                .disabled(disabled)
                .view(t, toggle);
            with_error(t, &key, check, error)
        },
    }
}

// Why: a select and a checkbox have no error slot of their own, so the
// error sits under the control in the danger ink, announced with it.
fn with_error(t: &Tokens, key: &str, control: El, error: Option<String>) -> El {
    let Some(words) = error else {
        return control;
    };
    col()
        .key(format!("{key}-field"))
        .gap(t.layout.space.xxs)
        .child(control.invalid(true).description(words.clone()))
        .child(
            text(words.clone())
                .key(format!("{key}-error"))
                .role("text")
                .label(words)
                .font(TextRole::Meta.style(t, SizeClass::Regular))
                .color(Tone::Danger.colors(t).fg)
                .wrap(),
        )
}
