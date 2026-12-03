//! Typed properties of a space and the values its variants carry.
//!
//! A definition is `{name, string?, type, selection?, tags?}`, where
//! `selection` and `tags` list `[value, label]` pairs. A value may be
//! `null` (unset); anything else must match its property's type, and a key
//! the space does not declare is refused. The free front matter of a variant
//! is not checked.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use systemprompt_identifiers::UserId;
use url::Url;

/// The value types a property may declare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PropertyType {
    Boolean,
    Integer,
    Float,
    Text,
    Char,
    Date,
    Datetime,
    Selection,
    Tags,
    User,
    Link,
}

/// One option of a selection or tags property, as `[value, label]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PropertyOption(pub String, pub String);

/// One property a space declares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PropertyDefinition {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string: Option<String>,
    #[serde(rename = "type")]
    pub kind: PropertyType,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub selection: Vec<PropertyOption>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<PropertyOption>,
}

/// The checked property definitions of a space.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct PropertySchema(Vec<PropertyDefinition>);

/// One property value of a variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum PropertyValue {
    Null,
    Bool(bool),
    Integer(i64),
    Float(f64),
    Text(String),
    List(Vec<Self>),
}

/// The property values of a variant, by property name.
pub type PropertyValues = BTreeMap<String, PropertyValue>;

/// Why a property schema or a set of values was refused.
#[derive(Debug, thiserror::Error)]
pub enum PropertyError {
    #[error("the property schema is not a list of definitions")]
    Shape(#[from] serde_json::Error),
    #[error("property name `{0}` must be lowercase letters, digits or `_`, starting with a letter")]
    InvalidName(String),
    #[error("property `{0}` is declared twice")]
    DuplicateName(String),
    #[error("property `{0}` needs a non-empty list of options")]
    MissingOptions(String),
    #[error("property `{0}` declares options its type does not take")]
    UnexpectedOptions(String),
    #[error("property `{property}` repeats the option `{value}`")]
    DuplicateOption { property: String, value: String },
    #[error("property `{0}` is not declared by the space")]
    Unknown(String),
    #[error("property `{property}` must be a {expected:?} value")]
    WrongType {
        property: String,
        expected: PropertyType,
    },
}

impl PropertySchema {
    pub fn new(definitions: Vec<PropertyDefinition>) -> Result<Self, PropertyError> {
        let schema = Self(definitions);
        schema.check()?;
        Ok(schema)
    }

    // Why: a schema document as stored or exchanged, checked here.
    pub fn parse(document: &serde_json::Value) -> Result<Self, PropertyError> {
        Self::new(Vec::<PropertyDefinition>::deserialize(document)?)
    }

    #[must_use]
    pub fn definitions(&self) -> &[PropertyDefinition] {
        &self.0
    }

    #[must_use]
    pub fn find(&self, name: &str) -> Option<&PropertyDefinition> {
        self.0.iter().find(|definition| definition.name == name)
    }

    pub fn validate(&self, values: &PropertyValues) -> Result<(), PropertyError> {
        values.iter().try_for_each(|(name, value)| {
            let definition = self
                .find(name)
                .ok_or_else(|| PropertyError::Unknown(name.clone()))?;
            if matches!(value, PropertyValue::Null) || definition.accepts(value) {
                Ok(())
            } else {
                Err(PropertyError::WrongType {
                    property: name.clone(),
                    expected: definition.kind,
                })
            }
        })
    }

    fn check(&self) -> Result<(), PropertyError> {
        let mut seen: Vec<&str> = Vec::new();
        for definition in &self.0 {
            if !is_property_name(&definition.name) {
                return Err(PropertyError::InvalidName(definition.name.clone()));
            }
            if seen.contains(&definition.name.as_str()) {
                return Err(PropertyError::DuplicateName(definition.name.clone()));
            }
            seen.push(&definition.name);
            definition.check_options()?;
        }
        Ok(())
    }
}

impl<'de> Deserialize<'de> for PropertySchema {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let definitions = Vec::<PropertyDefinition>::deserialize(deserializer)?;
        Self::new(definitions).map_err(serde::de::Error::custom)
    }
}

impl PropertyDefinition {
    fn check_options(&self) -> Result<(), PropertyError> {
        let (wanted, unwanted) = match self.kind {
            PropertyType::Selection => (Some(&self.selection), &self.tags),
            PropertyType::Tags => (Some(&self.tags), &self.selection),
            _ if self.selection.is_empty() => (None, &self.tags),
            _ => (None, &self.selection),
        };
        if !unwanted.is_empty() {
            return Err(PropertyError::UnexpectedOptions(self.name.clone()));
        }
        let Some(options) = wanted else {
            return Ok(());
        };
        if options.is_empty() {
            return Err(PropertyError::MissingOptions(self.name.clone()));
        }
        let mut values: Vec<&str> = Vec::new();
        for PropertyOption(value, _) in options {
            if values.contains(&value.as_str()) {
                return Err(PropertyError::DuplicateOption {
                    property: self.name.clone(),
                    value: value.clone(),
                });
            }
            values.push(value);
        }
        Ok(())
    }

    fn accepts(&self, value: &PropertyValue) -> bool {
        let text = match value {
            PropertyValue::Text(text) => Some(text.as_str()),
            _ => None,
        };
        match self.kind {
            PropertyType::Boolean => matches!(value, PropertyValue::Bool(_)),
            PropertyType::Integer => matches!(value, PropertyValue::Integer(_)),
            PropertyType::Float => {
                matches!(value, PropertyValue::Integer(_) | PropertyValue::Float(_))
            },
            PropertyType::Text => text.is_some(),
            PropertyType::Char => text.is_some_and(|text| !text.contains(['\n', '\r'])),
            PropertyType::Date => {
                text.is_some_and(|text| NaiveDate::parse_from_str(text, "%Y-%m-%d").is_ok())
            },
            PropertyType::Datetime => {
                text.is_some_and(|text| DateTime::parse_from_rfc3339(text).is_ok())
            },
            PropertyType::Selection => text.is_some_and(|text| has_option(&self.selection, text)),
            PropertyType::Tags => self.accepts_tags(value),
            PropertyType::User => text.is_some_and(|text| UserId::try_new(text).is_ok()),
            PropertyType::Link => text.is_some_and(is_web_link),
        }
    }

    fn accepts_tags(&self, value: &PropertyValue) -> bool {
        let PropertyValue::List(items) = value else {
            return false;
        };
        let mut picked: Vec<&str> = Vec::new();
        items.iter().all(|item| {
            let PropertyValue::Text(text) = item else {
                return false;
            };
            let fresh = !picked.contains(&text.as_str());
            picked.push(text);
            fresh && has_option(&self.tags, text)
        })
    }
}

fn has_option(options: &[PropertyOption], value: &str) -> bool {
    options
        .iter()
        .any(|PropertyOption(option, _)| option == value)
}

const PROPERTY_NAME_MAX: usize = 64;

fn is_property_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && name.len() <= PROPERTY_NAME_MAX
}

fn is_web_link(text: &str) -> bool {
    Url::parse(text).is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.has_host())
}
