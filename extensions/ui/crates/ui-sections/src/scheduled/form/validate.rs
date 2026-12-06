//! What the form can tell before asking the server, field by field, in
//! the order the form draws them: the same rules the routine schema and
//! the server's validation apply.

use std::collections::BTreeSet;

use super::model::{CloudFarm, FormLocation, RoutineForm};
use super::options_validate::{OptionField, OptionProblem, option_problems};
use super::schedule::{CronFault, IntervalUnit, RoutineTrigger, clock, cron_fault};
use crate::scheduled::credentials::CredentialHealth;

/// The field a problem belongs to, in the order the form draws them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RoutineFormField {
    Name,
    Prompt,
    Agent,
    Schedule,
    Once,
    Location,
    Inputs,
    Outputs,
    Credentials,
    Option(OptionField),
}

/// What is wrong with a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormProblem {
    NameRequired,
    PromptRequired,
    AgentRequired,
    Time,
    Days,
    Day,
    CronEmpty,
    Cron(CronFault),
    Interval,
    Zone,
    OncePast,
    CloudUnavailable,
    RowNameMissing,
    RowsRepeated(Vec<String>),
    CredentialsStale(Vec<String>),
    Option(OptionProblem),
}

// Why: what keeps the schedule as written from being saved, said as the
// person types; a cron still empty waits for the save.
#[must_use]
pub fn schedule_problem(form: &RoutineForm, saving: bool) -> Option<FormProblem> {
    let trigger = form.trigger;
    if trigger == RoutineTrigger::Manual || trigger == RoutineTrigger::Once {
        return None;
    }
    if systemprompt_ui_components::date_time::zone(&form.zone).is_none() {
        return Some(FormProblem::Zone);
    }
    let preset = form.preset();
    match trigger {
        RoutineTrigger::Cron if form.cron.text.trim().is_empty() => {
            saving.then_some(FormProblem::CronEmpty)
        },
        RoutineTrigger::Cron => cron_fault(&form.cron.text).map(FormProblem::Cron),
        RoutineTrigger::Interval => {
            let most = if preset.unit == IntervalUnit::Minutes {
                59
            } else {
                23
            };
            (!(1..=most).contains(&preset.every)).then_some(FormProblem::Interval)
        },
        _ if clock(&preset.time).is_none() => Some(FormProblem::Time),
        RoutineTrigger::Weekly if !preset.days.iter().any(|d| *d) => Some(FormProblem::Days),
        RoutineTrigger::Monthly if !(1..=31).contains(&preset.day) => Some(FormProblem::Day),
        _ => None,
    }
}

fn rows_problem(names: &[String]) -> Option<FormProblem> {
    let mut seen = BTreeSet::new();
    let mut twice = BTreeSet::new();
    for name in names.iter().filter(|n| !n.is_empty()) {
        if !seen.insert(name.clone()) {
            twice.insert(name.clone());
        }
    }
    (!twice.is_empty()).then(|| FormProblem::RowsRepeated(twice.into_iter().collect()))
}

fn io_problems(form: &RoutineForm, found: &mut Vec<(RoutineFormField, FormProblem)>) {
    let inputs: Vec<(String, bool)> = form
        .inputs
        .iter()
        .map(|r| (r.name.text.trim().to_owned(), r.value.text.is_empty()))
        .collect();
    if inputs.iter().any(|(name, empty)| name.is_empty() && !empty) {
        found.push((RoutineFormField::Inputs, FormProblem::RowNameMissing));
    } else if let Some(p) = rows_problem(&inputs.into_iter().map(|(n, _)| n).collect::<Vec<_>>()) {
        found.push((RoutineFormField::Inputs, p));
    }
    let outputs: Vec<String> = form
        .outputs
        .iter()
        .map(|r| r.name.text.trim().to_owned())
        .collect();
    if let Some(p) = rows_problem(&outputs) {
        found.push((RoutineFormField::Outputs, p));
    }
}

// Why: every problem the form finds before a save, first field first.
#[must_use]
pub fn problems(form: &RoutineForm) -> Vec<(RoutineFormField, FormProblem)> {
    let mut found = Vec::new();
    if form.name.text.trim().is_empty() {
        found.push((RoutineFormField::Name, FormProblem::NameRequired));
    }
    if form.prompt.text.trim().is_empty() {
        found.push((RoutineFormField::Prompt, FormProblem::PromptRequired));
    }
    if form.choices.agent_required && form.agent.is_none() {
        found.push((RoutineFormField::Agent, FormProblem::AgentRequired));
    }
    if let Some(p) = schedule_problem(form, true) {
        found.push((RoutineFormField::Schedule, p));
    }
    if form.trigger == RoutineTrigger::Once {
        match form.once_at() {
            None => found.push((RoutineFormField::Once, FormProblem::Zone)),
            Some(at) if at <= form.now => {
                found.push((RoutineFormField::Once, FormProblem::OncePast));
            },
            Some(_) => {},
        }
    }
    let cloud_ready = matches!(form.choices.cloud, CloudFarm::Available);
    if form.location == FormLocation::Cloud && !cloud_ready {
        found.push((RoutineFormField::Location, FormProblem::CloudUnavailable));
    }
    io_problems(form, &mut found);
    let stale: Vec<String> = form
        .choices
        .credentials
        .iter()
        .filter(|c| c.attached && c.health != CredentialHealth::Ready)
        .map(|c| c.name.clone())
        .collect();
    if !stale.is_empty() {
        found.push((
            RoutineFormField::Credentials,
            FormProblem::CredentialsStale(stale),
        ));
    }
    found.extend(
        option_problems(form)
            .into_iter()
            .map(|(f, p)| (RoutineFormField::Option(f), FormProblem::Option(p))),
    );
    found
}

pub type Found = [(RoutineFormField, FormProblem)];

// Why: the problems the fields show now, read once per draw: after a save
// was tried every field is checked as it changes; before, only the
// schedule speaks as typed.
#[must_use]
pub fn shown(form: &RoutineForm) -> Vec<(RoutineFormField, FormProblem)> {
    if form.attempted {
        return problems(form);
    }
    schedule_problem(form, false)
        .map(|p| vec![(RoutineFormField::Schedule, p)])
        .unwrap_or_default()
}

pub fn pick(found: &Found, field: RoutineFormField) -> Option<FormProblem> {
    found
        .iter()
        .find(|(f, _)| *f == field)
        .map(|(_, p)| p.clone())
}
