//! A form the agent asked the person to fill in:
//!
//! one control per field (a text field, a multiline field, a number field, a
//! select or a checkbox), each composed from the kit's own control, a mark on
//! the required ones, and a submit button.
//!
//! Submit checks every field and shows an error under each that fails (a
//! required field left empty, a number that does not parse); when none does it
//! hands the typed values to the caller and the form is disabled until the
//! caller clears the submit. The draft lives in the caller's state as a
//! [`FormDraft`], reached through an access function.

mod draft;
mod fields;

pub use draft::FormDraft;

use std::rc::Rc;

use crate::button::{ButtonKind, ButtonProps};
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row};

/// What kind of control a field is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    Multiline,
    Number,
    Select { options: Vec<String> },
    Checkbox,
}

/// One field of a form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormField {
    pub key: String,
    pub label: String,
    pub kind: FieldKind,
    pub required: bool,
    pub placeholder: Option<String>,
}

/// A field's typed value once the form validates.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldValue {
    Text(String),
    Number(f64),
    Bool(bool),
    Empty,
}

/// The words a form shows that are not the agent's: the default submit
/// label and the two validation errors. The view passes its own strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormWords {
    pub submit: String,
    pub required: String,
    pub not_a_number: String,
}

/// Lends the caller's draft to a handler.
pub type Access<S> = for<'a> fn(&'a mut S) -> &'a mut FormDraft;

/// Receives the typed values of a form that validated.
pub type OnSubmit<S> = Rc<dyn Fn(&mut S, Vec<(String, FieldValue)>)>;

/// Hears a select's choice or a checkbox's toggle as it happens.
pub type OnChange<S> = Rc<dyn Fn(&mut S, &str, FieldValue)>;

/// The handlers a form calls.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct FormEvents<S> {
    pub access: Access<S>,
    pub submit: OnSubmit<S>,
    pub change: Option<OnChange<S>>,
}

/// A form: its fields, the submit label and the words for its errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormView {
    key: String,
    label: String,
    fields: Vec<FormField>,
    submit_label: Option<String>,
    submit_key: Option<String>,
    words: FormWords,
}

impl FormView {
    pub fn new(key: impl Into<String>, label: impl Into<String>, words: FormWords) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            fields: Vec::new(),
            submit_label: None,
            submit_key: None,
            words,
        }
    }

    #[must_use]
    pub fn fields(mut self, fields: Vec<FormField>) -> Self {
        self.fields = fields;
        self
    }

    // Why: the agent's own label for the button; the words' default without one.
    #[must_use]
    pub fn submit_label(mut self, label: Option<String>) -> Self {
        self.submit_label = label;
        self
    }

    // Why: the submit button's key; `{key}-submit` without one.
    #[must_use]
    pub fn submit_key(mut self, key: impl Into<String>) -> Self {
        self.submit_key = Some(key.into());
        self
    }

    // Why: the select listboxes mount in `layer`, which the caller places at
    // its root with `rune_kit::root`, as for any select.
    pub fn view<S: 'static>(
        &self,
        t: &Tokens,
        draft: &FormDraft,
        layer: &mut Vec<El>,
        events: FormEvents<S>,
    ) -> El {
        let s = &t.layout.space;
        let FormEvents {
            access,
            submit,
            change,
        } = events;
        let mut form = col()
            .key(self.key.clone())
            .role("form")
            .label(self.label.clone())
            .busy(draft.submitting())
            .w_full()
            .gap(s.md);
        for field in &self.fields {
            let parts = fields::Parts {
                form: &self.key,
                draft,
                access,
                change: change.clone(),
            };
            form = form.child(fields::field(t, field, parts, layer));
        }
        let label = self
            .submit_label
            .clone()
            .unwrap_or_else(|| self.words.submit.clone());
        let key = self
            .submit_key
            .clone()
            .unwrap_or_else(|| format!("{}-submit", self.key));
        let (specs, words) = (self.fields.clone(), self.words.clone());
        let press = move |state: &mut S| {
            let values = {
                let draft = access(state);
                if draft.submitting() {
                    return;
                }
                let Some(values) = draft.validate(&specs, &words) else {
                    return;
                };
                draft.set_submitting(true);
                values
            };
            submit(state, values);
        };
        let busy = draft.submitting();
        let button = ButtonProps::new(key, label)
            .kind(ButtonKind::Primary)
            .busy(busy)
            .disabled(busy)
            .view(t, press);
        form.child(row().w_full().child(button))
    }
}
