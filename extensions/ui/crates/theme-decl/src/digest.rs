//! The theme digest and the JSON schema of the declaration.
//!
//! The digest is the lowercase hex SHA-256 of the declaration's canonical
//! JSON, so every artefact generated from one theme can name the same value.
//! The canonical form is the declaration as this crate serialises it (absent
//! optional fields omitted, the `$schema` editor hint dropped), written with
//! object keys sorted by their UTF-8 bytes, no whitespace, strings escaped as
//! `serde_json` escapes them, and numbers in one form: an integer, or a
//! float with no fractional part and magnitude below 2^53, is written as a
//! plain integer; any other float uses the shortest decimal that reads back
//! to the same `f64`, without an exponent. Two files that differ only in key
//! order, whitespace or number spelling have the same digest.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use schemars::{Schema, schema_for};
use serde_json::{Map, Number, Value};
use sha2::{Digest, Sha256};

use crate::decl::ThemeDecl;

const EXACT_INTEGER: f64 = 9_007_199_254_740_992.0;

#[must_use]
pub fn canonical_json(decl: &ThemeDecl) -> String {
    let unhinted = ThemeDecl {
        schema_url: None,
        ..decl.clone()
    };
    let mut out = String::new();
    match serde_json::to_value(&unhinted) {
        Ok(value) => write_value(&value, &mut out),
        Err(error) => out.push_str(&error.to_string()),
    }
    out
}

#[must_use]
pub fn digest(decl: &ThemeDecl) -> String {
    let hash = Sha256::digest(canonical_json(decl).as_bytes());
    let mut out = String::with_capacity(64);
    for byte in &hash {
        out.push(nibble(byte >> 4));
        out.push(nibble(byte & 0x0F));
    }
    out
}

#[must_use]
pub fn theme_schema() -> Schema {
    schema_for!(ThemeDecl)
}

fn nibble(value: u8) -> char {
    char::from_digit(u32::from(value), 16).unwrap_or('0')
}

// JSON: the canonical form walks arbitrary JSON to sort its keys.
fn write_value(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Value::Number(number) => write_number(number, out),
        Value::String(text) => write_string(text, out),
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_value(item, out);
            }
            out.push(']');
        },
        Value::Object(map) => write_object(map, out),
    }
}

// JSON: the canonical form walks arbitrary JSON to sort its keys.
fn write_object(map: &Map<String, Value>, out: &mut String) {
    let mut entries: Vec<(&String, &Value)> = map.iter().collect();
    entries.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    out.push('{');
    for (index, (key, item)) in entries.into_iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        write_string(key, out);
        out.push(':');
        write_value(item, out);
    }
    out.push('}');
}

fn write_string(text: &str, out: &mut String) {
    out.push_str(&Value::String(text.to_owned()).to_string());
}

fn write_number(number: &Number, out: &mut String) {
    if number.is_i64() || number.is_u64() {
        out.push_str(&number.to_string());
        return;
    }
    let value = number.as_f64().unwrap_or(0.0);
    if value.fract() == 0.0 && value.abs() < EXACT_INTEGER {
        out.push_str(&format!("{value:.0}"));
    } else {
        out.push_str(&value.to_string());
    }
}
