//! What a fact form draws: the kind's fields, their typed input and the form.

use systemprompt_screens::brain::BrainFailure;
use systemprompt_ui_components::theme::rune::TextEdit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactFieldKind {
    Text,
    Entity,
    Date,
    Number,
    Bool,
    Choice,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindField {
    pub name: String,
    pub label: String,
    pub kind: FactFieldKind,
    pub required: bool,
    pub fixed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub subject: String,
    pub fields: Vec<KindField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicInfo {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FieldInput {
    pub name: String,
    pub label: String,
    pub kind: Option<FactFieldKind>,
    pub required: bool,
    pub fixed: bool,
    pub edit: TextEdit,
    pub flag: bool,
}

impl FieldInput {
    #[must_use]
    pub fn of(field: &KindField, text: &str) -> Self {
        Self {
            name: field.name.clone(),
            label: field.label.clone(),
            kind: Some(field.kind),
            required: field.required,
            fixed: field.fixed,
            edit: TextEdit::new(text),
            flag: matches!(text, "true" | "yes"),
        }
    }

    #[must_use]
    pub fn filled(&self) -> bool {
        self.kind == Some(FactFieldKind::Bool) || !self.edit.text.trim().is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FieldsForm {
    pub fields: Vec<FieldInput>,
    pub sending: bool,
    pub refused: Option<BrainFailure>,
    pub invalid: Option<String>,
}

impl FieldsForm {
    #[must_use]
    pub fn ready(&self) -> bool {
        !self.sending && self.fields.iter().all(|f| !f.required || f.filled())
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FactForm {
    pub kinds: Vec<KindInfo>,
    pub kind: Option<String>,
    pub subject: TextEdit,
    pub fields: FieldsForm,
}

impl FactForm {
    #[must_use]
    pub fn picked(&self) -> Option<&KindInfo> {
        let kind = self.kind.as_deref()?;
        self.kinds.iter().find(|k| k.id == kind)
    }
}
