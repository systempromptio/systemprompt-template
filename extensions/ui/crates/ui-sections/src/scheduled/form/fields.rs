//! The fields a backend declares for the routine form, as data.
//!
//! Their kind (text, a choice, a switch, a secret), the section each sits in,
//! a default, and the other field's value that shows one. The form draws and
//! checks them without knowing the backend.

use std::collections::BTreeMap;

/// A backend field's value: text (a choice and a secret are text too) or a
/// switch.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FieldValue {
    Text(String),
    On(bool),
}

/// How a backend field is edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FieldKind {
    #[default]
    Text,
    Select,
    Toggle,
    Secret,
}

/// One choice of a select field; `unavailable` says why it cannot be picked.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FieldChoice {
    pub value: String,
    pub label: String,
    pub unavailable: Option<String>,
}

/// One field a backend declares, its label and help in the backend's words.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BackendField {
    pub key: String,
    pub section: String,
    pub label: String,
    pub help: Option<String>,
    pub kind: FieldKind,
    pub choices: Vec<FieldChoice>,
    pub required: bool,
    pub default: Option<FieldValue>,
    pub when: Option<(String, FieldValue)>,
}

pub type FieldValues = BTreeMap<String, FieldValue>;

// Why: the value a field has: what the person set, else its default.
#[must_use]
pub fn value_of<'a>(field: &'a BackendField, values: &'a FieldValues) -> Option<&'a FieldValue> {
    values.get(&field.key).or(field.default.as_ref())
}

// Why: a field is shown always, or while the field its `when` names holds
// the value it asks for; a hidden field is neither drawn nor checked.
#[must_use]
pub fn shown(field: &BackendField, fields: &[BackendField], values: &FieldValues) -> bool {
    let Some((key, equals)) = &field.when else {
        return true;
    };
    let other = fields
        .iter()
        .find(|f| &f.key == key)
        .map_or_else(|| values.get(key), |f| value_of(f, values));
    other == Some(equals)
}

// Why: the shown fields by section, each section where its first field is
// declared and its fields in declared order.
#[must_use]
pub fn sections<'a>(
    fields: &'a [BackendField],
    values: &FieldValues,
) -> Vec<(&'a str, Vec<usize>)> {
    let mut out: Vec<(&str, Vec<usize>)> = Vec::new();
    for (i, field) in fields.iter().enumerate() {
        if !shown(field, fields, values) {
            continue;
        }
        if let Some((_, at)) = out.iter_mut().find(|(s, _)| *s == field.section) {
            at.push(i);
        } else {
            out.push((field.section.as_str(), vec![i]));
        }
    }
    out
}

// Why: the values a new routine starts with: every declared default.
#[must_use]
pub fn defaults(fields: &[BackendField]) -> FieldValues {
    fields
        .iter()
        .filter_map(|f| f.default.clone().map(|v| (f.key.clone(), v)))
        .collect()
}

#[must_use]
pub fn is_empty(value: Option<&FieldValue>) -> bool {
    matches!(value, None | Some(FieldValue::Text(_))) && text_of(value).trim().is_empty()
}

#[must_use]
pub fn text_of(value: Option<&FieldValue>) -> &str {
    match value {
        Some(FieldValue::Text(text)) => text,
        _ => "",
    }
}
