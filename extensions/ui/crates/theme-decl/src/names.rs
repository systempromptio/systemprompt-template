//! Closed name sets and validated open names used by the theme declaration.
//!
//! Every group whose key set is fixed by the product (role groups, scales,
//! motion names) is written once through `closed_set!`, which produces the
//! struct holding one value per key, the key enum, and lookup and mapping
//! between them. Open names (ramps, theme ids, CSS custom properties) are
//! newtypes that refuse malformed text when they are read. A token name keys
//! the open maps (extras, gradients, named shadows, extra scale steps,
//! durations); it may start with a digit so steps such as `05` or `2xs`
//! keep the site's own spelling.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::borrow::Cow;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

macro_rules! closed_set {
    ($set:ident, $key:ident { $($field:ident => $variant:ident),+ $(,)? }) => {
        #[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize, ::schemars::JsonSchema)]
        #[serde(deny_unknown_fields)]
        pub struct $set<V> {
            $(pub $field: V),+
        }

        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
            ::serde::Serialize, ::serde::Deserialize, ::schemars::JsonSchema,
        )]
        #[serde(rename_all = "snake_case")]
        pub enum $key {
            $($variant),+
        }

        impl $key {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => stringify!($field)),+
                }
            }

            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($field) => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }

        impl ::std::fmt::Display for $key {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(self.name())
            }
        }

        impl<V> $set<V> {
            #[must_use]
            pub const fn get(&self, key: $key) -> &V {
                match key {
                    $($key::$variant => &self.$field),+
                }
            }

            pub fn try_map<W, E>(
                &self,
                mut f: impl FnMut($key, &V) -> Result<W, E>,
            ) -> Result<$set<W>, E> {
                Ok($set {
                    $($field: f($key::$variant, &self.$field)?),+
                })
            }
        }
    };
}

pub(crate) use closed_set;

/// A name read from a theme file that does not match its pattern.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{kind} {value:?} does not match {pattern}")]
pub struct NameError {
    pub kind: &'static str,
    pub pattern: &'static str,
    pub value: String,
}

fn is_slug(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_token(text: &str) -> bool {
    let mut chars = text.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_date(text: &str) -> bool {
    let number = |part: &str| {
        part.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    match text.split('-').collect::<Vec<_>>().as_slice() {
        [year, month, day] if year.len() == 4 && month.len() == 2 && day.len() == 2 => {
            number(year).is_some()
                && number(month).is_some_and(|m| (1..=12).contains(&m))
                && number(day).is_some_and(|d| (1..=31).contains(&d))
        },
        _ => false,
    }
}

fn is_css_var(text: &str) -> bool {
    text.strip_prefix("--sp-").is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    })
}

macro_rules! pattern_name {
    ($name:ident, $kind:literal, $pattern:literal, $check:path) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = NameError;

            fn try_from(value: String) -> Result<Self, NameError> {
                if $check(&value) {
                    Ok(Self(value))
                } else {
                    Err(NameError { kind: $kind, pattern: $pattern, value })
                }
            }
        }

        impl TryFrom<&str> for $name {
            type Error = NameError;

            fn try_from(value: &str) -> Result<Self, NameError> {
                Self::try_from(value.to_owned())
            }
        }

        impl From<$name> for String {
            fn from(name: $name) -> Self {
                name.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl JsonSchema for $name {
            fn schema_name() -> Cow<'static, str> {
                Cow::Borrowed(stringify!($name))
            }

            fn json_schema(_: &mut SchemaGenerator) -> Schema {
                json_schema!({ "type": "string", "pattern": $pattern })
            }
        }
    };
}

pattern_name!(ThemeId, "theme id", "^[a-z][a-z0-9-]*$", is_slug);
pattern_name!(RampName, "ramp name", "^[a-z][a-z0-9-]*$", is_slug);
pattern_name!(TokenName, "token name", "^[a-z0-9][a-z0-9-]*$", is_token);
pattern_name!(IsoDate, "date", "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", is_date);
pattern_name!(
    CssVar,
    "css custom property",
    "^--sp-[a-z0-9-]+$",
    is_css_var
);
