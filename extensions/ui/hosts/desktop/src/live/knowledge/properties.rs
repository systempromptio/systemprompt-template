//! A space's typed properties drawn as the views' property fields, and the
//! edits of them turned back into the values a save sends.

use std::collections::BTreeMap;

use systemprompt_models::knowledge::{
    PropertyDefinition, PropertyOption, PropertySchema, PropertyType, PropertyValue, PropertyValues,
};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::knowledge::document::{
    KnowledgeProperty, PropertyChoice, PropertyField, WordsKind,
};

const fn words_kind(kind: PropertyType) -> Option<WordsKind> {
    Some(match kind {
        PropertyType::Integer => WordsKind::Integer,
        PropertyType::Float => WordsKind::Float,
        PropertyType::Text => WordsKind::Text,
        PropertyType::Char => WordsKind::Char,
        PropertyType::Date => WordsKind::Date,
        PropertyType::Datetime => WordsKind::Datetime,
        PropertyType::User => WordsKind::User,
        PropertyType::Link => WordsKind::Link,
        PropertyType::Boolean | PropertyType::Selection | PropertyType::Tags => return None,
    })
}

fn choices(options: &[PropertyOption]) -> Vec<PropertyChoice> {
    options
        .iter()
        .map(|PropertyOption(value, label)| PropertyChoice {
            value: value.clone(),
            label: label.clone(),
        })
        .collect()
}

#[must_use]
pub(super) fn shown(value: Option<&PropertyValue>) -> String {
    match value {
        Some(PropertyValue::Text(text)) => text.clone(),
        Some(PropertyValue::Integer(n)) => n.to_string(),
        Some(PropertyValue::Float(n)) => n.to_string(),
        Some(PropertyValue::Bool(on)) => on.to_string(),
        Some(PropertyValue::Null | PropertyValue::List(_)) | None => String::new(),
    }
}

fn texts(value: Option<&PropertyValue>) -> Vec<String> {
    match value {
        Some(PropertyValue::List(items)) => items
            .iter()
            .filter_map(|i| match i {
                PropertyValue::Text(t) => Some(t.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn field(
    def: &PropertyDefinition,
    values: &PropertyValues,
    fields: &BTreeMap<String, TextEdit>,
) -> PropertyField {
    let value = values.get(&def.name);
    match def.kind {
        PropertyType::Boolean => {
            PropertyField::Flag(matches!(value, Some(PropertyValue::Bool(true))))
        },
        PropertyType::Selection => PropertyField::Choice {
            options: choices(&def.selection),
            value: Some(shown(value)).filter(|v| !v.is_empty()),
        },
        PropertyType::Tags => PropertyField::Tags {
            options: choices(&def.tags),
            values: texts(value),
        },
        kind => PropertyField::Words {
            kind: words_kind(kind).unwrap_or(WordsKind::Text),
            value: fields
                .get(&def.name)
                .map_or_else(|| shown(value), |edit| edit.text.clone()),
        },
    }
}

#[must_use]
pub(super) fn properties(
    schema: &PropertySchema,
    values: &PropertyValues,
    fields: &BTreeMap<String, TextEdit>,
) -> Vec<KnowledgeProperty> {
    schema
        .definitions()
        .iter()
        .map(|def| KnowledgeProperty {
            name: def.name.clone(),
            label: def.string.clone().unwrap_or_else(|| def.name.clone()),
            field: field(def, values, fields),
        })
        .collect()
}

#[must_use]
pub(super) fn fields_for(
    schema: &PropertySchema,
    values: &PropertyValues,
) -> BTreeMap<String, TextEdit> {
    schema
        .definitions()
        .iter()
        .filter(|def| words_kind(def.kind).is_some())
        .map(|def| {
            (
                def.name.clone(),
                TextEdit::new(shown(values.get(&def.name))),
            )
        })
        .collect()
}

// Why: words become the type the space declares where they read as it; the
// instance refuses the rest by name, which the save names.
fn words_value(kind: PropertyType, text: &str) -> PropertyValue {
    let text = text.trim();
    if text.is_empty() {
        return PropertyValue::Null;
    }
    match kind {
        PropertyType::Integer => text.parse().map_or_else(
            |_| PropertyValue::Text(text.to_owned()),
            PropertyValue::Integer,
        ),
        PropertyType::Float => text.parse().map_or_else(
            |_| PropertyValue::Text(text.to_owned()),
            PropertyValue::Float,
        ),
        _ => PropertyValue::Text(text.to_owned()),
    }
}

pub(super) fn apply_words(
    schema: &PropertySchema,
    fields: &BTreeMap<String, TextEdit>,
    values: &mut PropertyValues,
) {
    for def in schema.definitions() {
        if let Some(edit) = fields.get(&def.name) {
            values.insert(def.name.clone(), words_value(def.kind, &edit.text));
        }
    }
}

pub(super) fn toggle_flag(values: &mut PropertyValues, name: &str) {
    let on = matches!(values.get(name), Some(PropertyValue::Bool(true)));
    values.insert(name.to_owned(), PropertyValue::Bool(!on));
}

pub(super) fn choose(values: &mut PropertyValues, name: &str, value: &str) {
    values.insert(name.to_owned(), PropertyValue::Text(value.to_owned()));
}

pub(super) fn toggle_tag(values: &mut PropertyValues, name: &str, value: &str) {
    let mut list = texts(values.get(name));
    if list.iter().any(|v| v == value) {
        list.retain(|v| v != value);
    } else {
        list.push(value.to_owned());
    }
    values.insert(
        name.to_owned(),
        PropertyValue::List(list.into_iter().map(PropertyValue::Text).collect()),
    );
}
