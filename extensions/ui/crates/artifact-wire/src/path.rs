//! A path into a tool result: dotted keys and bracketed indexes, as
//! `items[0].name`; the empty path is the result itself.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::error::WireError;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Path {
    text: String,
    steps: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Step {
    Key(String),
    Index(usize),
}

#[derive(Debug, Clone, Copy)]
pub enum Walk<'a> {
    // JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
    Found(&'a Value),
    // JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
    Lost { reached: &'a Value },
}

impl Path {
    pub fn parse(s: &str) -> Result<Self, WireError> {
        let bad = || WireError::BadPath(s.to_owned());
        let mut steps = Vec::new();
        if s.is_empty() {
            return Ok(Self {
                text: String::new(),
                steps,
            });
        }
        let mut rest = s;
        let mut first = true;
        while !rest.is_empty() {
            if let Some(after) = rest.strip_prefix('[') {
                let close = after.find(']').ok_or_else(bad)?;
                let digits = &after[..close];
                if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(bad());
                }
                steps.push(Step::Index(digits.parse().ok().ok_or_else(bad)?));
                rest = &after[close + 1..];
            } else {
                let body = if first {
                    rest
                } else {
                    rest.strip_prefix('.').ok_or_else(bad)?
                };
                let end = body.find(['.', '[']).unwrap_or(body.len());
                let key = &body[..end];
                if key.is_empty() || key.contains(']') {
                    return Err(bad());
                }
                steps.push(Step::Key(key.to_owned()));
                rest = &body[end..];
            }
            first = false;
        }
        Ok(Self {
            text: s.to_owned(),
            steps,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    // JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
    pub fn walk<'a>(&self, value: &'a Value) -> Walk<'a> {
        let mut here = value;
        for step in &self.steps {
            let next = match step {
                Step::Key(key) => here.get(key.as_str()),
                Step::Index(index) => here.get(*index),
            };
            match next {
                Some(found) => here = found,
                None => return Walk::Lost { reached: here },
            }
        }
        Walk::Found(here)
    }

    // JSON: an MCP tool result, whose shape is the tool's own; it is read by path.
    pub fn get<'a>(&self, value: &'a Value) -> Option<&'a Value> {
        match self.walk(value) {
            Walk::Found(found) => Some(found),
            Walk::Lost { .. } => None,
        }
    }
}

impl Serialize for Path {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text)
    }
}

impl<'de> Deserialize<'de> for Path {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}
