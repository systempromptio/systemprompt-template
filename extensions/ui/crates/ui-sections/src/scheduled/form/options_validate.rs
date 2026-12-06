//! What the options can tell before a save.
//!
//! A local task needs its folder,
//! a repository is an https address, each connector and variable is whole
//! and named once, Large only where the cloud offers it, retry within its
//! bounds, and every shown backend field the backend requires.

use std::collections::BTreeSet;

use super::fields::{FieldKind, is_empty, sections, text_of, value_of};
use super::model::{FormLocation, RoutineForm};
use super::options::CloudSize;

/// The option a problem belongs to; a backend field by its place in the
/// host's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OptionField {
    Folder,
    Repository,
    Connectors,
    Variables,
    Size,
    Retry,
    Backend(usize),
}

/// What is wrong with an option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionProblem {
    FolderRequired,
    RepositoryHttps,
    ConnectorName,
    ConnectorSecret,
    ConnectorUrl,
    ConnectorsRepeated(Vec<String>),
    TooMany(usize),
    VariableName,
    VariableSecret,
    VariablesRepeated(Vec<String>),
    SizeUnavailable,
    RetryAttempts,
    RetryMinutes,
    FieldRequired,
    FieldChoice,
    FieldUnavailable(String),
}

pub const RETRY_ATTEMPTS: (u32, u32) = (1, 5);
pub const RETRY_MINUTES: (u32, u32) = (1, 1440);

fn https(text: &str) -> bool {
    text.strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty() && !rest.contains(char::is_whitespace))
}

// Why: a variable is named as the shell takes it: capitals, digits and
// underscores, not starting with a digit.
#[must_use]
pub fn variable_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_uppercase() || c == '_')
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn repeated(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut twice = BTreeSet::new();
    for name in names.filter(|n| !n.is_empty()) {
        if !seen.insert(name.clone()) {
            twice.insert(name);
        }
    }
    twice.into_iter().collect()
}

type Found = Vec<(OptionField, OptionProblem)>;

fn connectors(form: &RoutineForm, found: &mut Found) {
    let draft = form
        .options
        .draft(form.location, &form.choices.options.fields)
        .connectors;
    let max = form.choices.options.connectors_max;
    let problem = if max > 0 && draft.len() > max {
        Some(OptionProblem::TooMany(max))
    } else if draft.iter().any(|c| c.name.is_empty()) {
        Some(OptionProblem::ConnectorName)
    } else if draft.iter().any(|c| c.credential.is_empty()) {
        Some(OptionProblem::ConnectorSecret)
    } else if draft
        .iter()
        .any(|c| c.url.as_deref().is_some_and(|u| !https(u)))
    {
        Some(OptionProblem::ConnectorUrl)
    } else {
        let twice = repeated(draft.iter().map(|c| c.name.clone()));
        (!twice.is_empty()).then_some(OptionProblem::ConnectorsRepeated(twice))
    };
    found.extend(problem.map(|p| (OptionField::Connectors, p)));
}

fn variables(form: &RoutineForm, found: &mut Found) {
    let draft = form
        .options
        .draft(form.location, &form.choices.options.fields)
        .variables;
    let max = form.choices.options.variables_max;
    let problem = if max > 0 && draft.len() > max {
        Some(OptionProblem::TooMany(max))
    } else if draft.iter().any(|(n, _)| !variable_name(n)) {
        Some(OptionProblem::VariableName)
    } else if draft.iter().any(|(_, c)| c.is_empty()) {
        Some(OptionProblem::VariableSecret)
    } else {
        let twice = repeated(draft.iter().map(|(n, _)| n.clone()));
        (!twice.is_empty()).then_some(OptionProblem::VariablesRepeated(twice))
    };
    found.extend(problem.map(|p| (OptionField::Variables, p)));
}

fn retry(form: &RoutineForm, found: &mut Found) {
    let Some(retry) = form
        .options
        .draft(form.location, &form.choices.options.fields)
        .retry
    else {
        return;
    };
    if !(RETRY_ATTEMPTS.0..=RETRY_ATTEMPTS.1).contains(&retry.attempts) {
        found.push((OptionField::Retry, OptionProblem::RetryAttempts));
    } else if !(RETRY_MINUTES.0..=RETRY_MINUTES.1).contains(&retry.minutes) {
        found.push((OptionField::Retry, OptionProblem::RetryMinutes));
    }
}

fn backend(form: &RoutineForm, found: &mut Found) {
    let fields = &form.choices.options.fields;
    let values = form.options.draft(form.location, fields).values;
    for (_, at) in sections(fields, &values) {
        for i in at {
            let field = &fields[i];
            let value = value_of(field, &values);
            let problem = if field.required && is_empty(value) {
                Some(OptionProblem::FieldRequired)
            } else if field.kind == FieldKind::Select && !is_empty(value) {
                let text = text_of(value);
                field
                    .choices
                    .iter()
                    .find(|c| c.value == text)
                    .map_or(Some(OptionProblem::FieldChoice), |c| {
                        c.unavailable.clone().map(OptionProblem::FieldUnavailable)
                    })
            } else {
                None
            };
            found.extend(problem.map(|p| (OptionField::Backend(i), p)));
        }
    }
}

// Why: every option problem before a save, in the order the form draws
// them. A folder is required only where the host can choose one.
#[must_use]
pub fn option_problems(form: &RoutineForm) -> Found {
    let mut found = Vec::new();
    let cloud = form.location == FormLocation::Cloud;
    if !cloud && form.choices.options.folder && form.options.folder.is_none() {
        found.push((OptionField::Folder, OptionProblem::FolderRequired));
    }
    let repository = form.options.repository.text.trim();
    if cloud && !repository.is_empty() && !https(repository) {
        found.push((OptionField::Repository, OptionProblem::RepositoryHttps));
    }
    if cloud && form.options.size == CloudSize::Large && !form.choices.options.large {
        found.push((OptionField::Size, OptionProblem::SizeUnavailable));
    }
    connectors(form, &mut found);
    variables(form, &mut found);
    retry(form, &mut found);
    backend(form, &mut found);
    found
}
