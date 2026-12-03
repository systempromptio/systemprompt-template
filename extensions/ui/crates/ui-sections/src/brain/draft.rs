//! What a person types into the Brain's forms, read into what is sent: a
//! new fact's kind, subject and fields, and the fields of an open fact. A
//! field is one line, `name: value`; the instance holds each kind's
//! declaration and types the values.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::model::FieldLine;
use super::words::BrainSay;

/// What a fact is about: a kind of thing and which one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Subject {
    pub kind: String,
    pub id: String,
}

/// A fact as a person entered it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnterDraft {
    pub kind: String,
    pub subject: Subject,
    pub fields: Vec<FieldLine>,
}

/// Why a form is not sent yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum DraftProblem {
    #[error("the fact has no kind")]
    Kind,
    #[error("the subject is not written as kind:name")]
    Subject,
    #[error("the fact has no fields")]
    NoFields,
    #[error("line {line} is not written as name: value")]
    Field { line: usize },
    #[error("a dispute needs a reason")]
    Reason,
}

impl DraftProblem {
    #[must_use]
    pub fn text(self, locale: Locale) -> String {
        let key = match self {
            Self::Kind => BrainSay::NeedKind,
            Self::Subject => BrainSay::NeedSubject,
            Self::NoFields => BrainSay::NeedFields,
            Self::Field { line } => {
                return BrainSay::BadField.say(locale, &[("line", &line.to_string())]);
            },
            Self::Reason => BrainSay::NeedReason,
        };
        key.text(locale).to_owned()
    }
}

// Why: blank lines are skipped; every other line names a field before its
// first colon. `line` counts from one, as a person reads the form.
pub fn parse_fields(text: &str) -> Result<Vec<FieldLine>, DraftProblem> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(at, line)| {
            let problem = DraftProblem::Field { line: at + 1 };
            let (name, value) = line.split_once(':').ok_or(problem)?;
            let name = name.trim();
            if name.is_empty() {
                return Err(problem);
            }
            Ok(FieldLine {
                name: name.to_owned(),
                value: value.trim().to_owned(),
            })
        })
        .collect()
}

// Why: the fields as the form shows them, one line each.
#[must_use]
pub fn field_lines(fields: &[FieldLine]) -> String {
    fields
        .iter()
        .map(|field| format!("{}: {}", field.name, field.value))
        .collect::<Vec<_>>()
        .join("\n")
}

fn subject(text: &str) -> Result<Subject, DraftProblem> {
    match text.trim().split_once(':') {
        Some((kind, id)) if !kind.trim().is_empty() && !id.trim().is_empty() => Ok(Subject {
            kind: kind.trim().to_owned(),
            id: id.trim().to_owned(),
        }),
        _ => Err(DraftProblem::Subject),
    }
}

impl EnterDraft {
    pub fn parse(kind: &str, about: &str, fields: &str) -> Result<Self, DraftProblem> {
        let kind = kind.trim();
        if kind.is_empty() {
            return Err(DraftProblem::Kind);
        }
        let subject = subject(about)?;
        let fields = parse_fields(fields)?;
        if fields.is_empty() {
            return Err(DraftProblem::NoFields);
        }
        Ok(Self {
            kind: kind.to_owned(),
            subject,
            fields,
        })
    }
}
