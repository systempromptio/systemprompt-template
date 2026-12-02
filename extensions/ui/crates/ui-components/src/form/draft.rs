//! What a form holds while it is filled in, kept in the caller's state: the
//! text of each text, multiline and number field, each select's choice,
//! each checkbox, the select that is open, the errors the last submit found
//! and whether a submit is in flight. Validation reads it against the
//! fields and turns it into typed values.

use std::collections::BTreeMap;

use crate::theme::rune::TextEdit;

use super::{FieldKind, FieldValue, FormField, FormWords};

#[derive(Debug, Clone, Copy)]
enum Invalid {
    Required,
    NotANumber,
}

/// A form's draft values, owned by the caller and lent to the form each frame.
#[derive(Debug, Clone, Default)]
pub struct FormDraft {
    edits: BTreeMap<String, TextEdit>,
    choices: BTreeMap<String, String>,
    checks: BTreeMap<String, bool>,
    errors: BTreeMap<String, String>,
    open: Option<String>,
    submitting: bool,
}

impl FormDraft {
    #[must_use]
    pub fn edit(&self, key: &str) -> Option<&TextEdit> {
        self.edits.get(key)
    }

    pub fn edit_mut(&mut self, key: &str) -> &mut TextEdit {
        self.edits.entry(key.to_owned()).or_default()
    }

    // Why: seeds or replaces a text field's words, as when the agent's new
    // version of the form arrives with a value filled in.
    pub fn set_text(&mut self, key: &str, words: impl Into<String>) {
        self.edits.insert(key.to_owned(), TextEdit::new(words));
    }

    #[must_use]
    pub fn choice(&self, key: &str) -> Option<&str> {
        self.choices.get(key).map(String::as_str)
    }

    pub fn set_choice(&mut self, key: &str, value: &str) {
        self.errors.remove(key);
        self.choices.insert(key.to_owned(), value.to_owned());
    }

    #[must_use]
    pub fn checked(&self, key: &str) -> bool {
        self.checks.get(key).copied().unwrap_or(false)
    }

    pub fn toggle(&mut self, key: &str) -> bool {
        self.errors.remove(key);
        let next = !self.checked(key);
        self.checks.insert(key.to_owned(), next);
        next
    }

    #[must_use]
    pub fn is_open(&self, key: &str) -> bool {
        self.open.as_deref() == Some(key)
    }

    pub fn set_open(&mut self, key: &str, open: bool) {
        if open {
            self.open = Some(key.to_owned());
        } else if self.is_open(key) {
            self.open = None;
        }
    }

    #[must_use]
    pub fn error(&self, key: &str) -> Option<&str> {
        self.errors.get(key).map(String::as_str)
    }

    #[must_use]
    pub const fn errors(&self) -> &BTreeMap<String, String> {
        &self.errors
    }

    #[must_use]
    pub const fn submitting(&self) -> bool {
        self.submitting
    }

    // Why: the host clears it once the submit it raised has landed or failed.
    pub const fn set_submitting(&mut self, submitting: bool) {
        self.submitting = submitting;
    }

    // Why: Checks every field and records an error per field that fails; the
    // typed values in field order when none does, so a submit either sends
    // them all or reports every field that needs the person.
    pub fn validate(
        &mut self,
        fields: &[FormField],
        words: &FormWords,
    ) -> Option<Vec<(String, FieldValue)>> {
        self.errors.clear();
        let mut values = Vec::with_capacity(fields.len());
        for field in fields {
            match self.value(field) {
                Ok(value) => values.push((field.key.clone(), value)),
                Err(invalid) => {
                    let error = match invalid {
                        Invalid::Required => words.required.clone(),
                        Invalid::NotANumber => words.not_a_number.clone(),
                    };
                    self.errors.insert(field.key.clone(), error);
                },
            }
        }
        self.errors.is_empty().then_some(values)
    }

    fn value(&self, field: &FormField) -> Result<FieldValue, Invalid> {
        let required = || {
            if field.required {
                Err(Invalid::Required)
            } else {
                Ok(FieldValue::Empty)
            }
        };
        let typed = self
            .edit(&field.key)
            .map(|e| e.text.trim().to_owned())
            .unwrap_or_default();
        match &field.kind {
            FieldKind::Text | FieldKind::Multiline | FieldKind::Number if typed.is_empty() => {
                required()
            },
            FieldKind::Text | FieldKind::Multiline => Ok(FieldValue::Text(typed)),
            FieldKind::Number => typed
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .map(FieldValue::Number)
                .ok_or(Invalid::NotANumber),
            FieldKind::Select { .. } => self
                .choice(&field.key)
                .map_or_else(required, |choice| Ok(FieldValue::Text(choice.to_owned()))),
            FieldKind::Checkbox if field.required && !self.checked(&field.key) => {
                Err(Invalid::Required)
            },
            FieldKind::Checkbox => Ok(FieldValue::Bool(self.checked(&field.key))),
        }
    }
}
