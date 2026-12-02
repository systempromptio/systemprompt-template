//! A routine read into the form and written back: the form's draft to and
//! from core's definition, keeping every option the form does not show, and
//! a credential granted to a routine by naming it in the definition.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde_json::Value;
use systemprompt_routines::clock::{CronProblem, ZonedCron, cron_problem};
use systemprompt_routines::credentials::credential_refs;
use systemprompt_routines::model::{
    OpenFields, RoutineCredentialKind, RoutineDefinition, RoutineInstructions, RoutineOnce,
    RoutineSchedule,
};
use systemprompt_ui_views::scheduled::form::{FormLocation, RoutineDraft, RoutineWhen};

use super::effect::ScheduledProblem;
use super::rows::instructions_text;
use super::words::ScheduledHostWords as W;

pub(super) const LOCATION: &str = "location";
pub(super) const CLOUD: &str = "cloud";
const INPUTS: &str = "inputs";
const OUTPUTS: &str = "outputs";
const VARIABLES: &str = "envCredentials";
const ACCESS: &str = "access";
// Why: a once routine's moment is read back in UTC; the definition keeps
// the instant, not the zone it was picked in.
const UTC: &str = "UTC";

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(|v| serde_json::from_value::<Vec<String>>(v.clone()).ok())
        .unwrap_or_default()
}

fn pairs(value: Option<&Value>) -> Vec<(String, String)> {
    value
        .and_then(|v| serde_json::from_value::<BTreeMap<String, String>>(v.clone()).ok())
        .map(|map| map.into_iter().collect())
        .unwrap_or_default()
}

fn when_of(definition: &RoutineDefinition) -> RoutineWhen {
    if let Some(once) = definition.once {
        let at = DateTime::<Utc>::from_timestamp_millis(once.at).unwrap_or_default();
        return RoutineWhen::Once {
            at,
            zone: UTC.to_owned(),
        };
    }
    definition
        .schedule
        .as_ref()
        .map_or(RoutineWhen::Manual, |s| RoutineWhen::Cron {
            cron: s.cron.clone(),
            zone: s.timezone.clone(),
        })
}

#[must_use]
pub(super) fn draft_of(definition: &RoutineDefinition) -> RoutineDraft {
    RoutineDraft {
        name: definition.name.clone(),
        prompt: instructions_text(&definition.instructions),
        agent: definition.agent.clone(),
        model: definition.model.clone(),
        when: when_of(definition),
        location: if definition.option_str(LOCATION) == Some(CLOUD) {
            FormLocation::Cloud
        } else {
            FormLocation::Local
        },
        inputs: pairs(definition.options.get(INPUTS)),
        outputs: strings(definition.options.get(OUTPUTS)),
        credentials: credential_refs(definition)
            .into_iter()
            .map(|r| r.name.as_str().to_owned())
            .collect(),
        enabled: definition.enabled,
    }
}

const fn blank() -> RoutineDefinition {
    RoutineDefinition {
        name: String::new(),
        instructions: RoutineInstructions::Prompt {
            text: String::new(),
        },
        agent: None,
        model: None,
        schedule: None,
        enabled: true,
        options: BTreeMap::new(),
        template: None,
        once: None,
        event: None,
        check: None,
        retry: None,
        extra: OpenFields::new(),
    }
}

fn instructions(base: &RoutineInstructions, text: String) -> RoutineInstructions {
    match base {
        RoutineInstructions::Prompt { .. } => RoutineInstructions::Prompt { text },
        RoutineInstructions::Skill { skill, .. } => RoutineInstructions::Skill {
            skill: skill.clone(),
            text: Some(text),
        },
        RoutineInstructions::Agent { agent, .. } => RoutineInstructions::Agent {
            agent: agent.clone(),
            input: text,
        },
        RoutineInstructions::Command { .. } => RoutineInstructions::Command { command: text },
    }
}

fn set_option(options: &mut BTreeMap<String, Value>, key: &str, value: Option<Value>) {
    match value {
        Some(value) => {
            options.insert(key.to_owned(), value);
        },
        None => {
            options.remove(key);
        },
    }
}

fn schedule_of(base: Option<&RoutineSchedule>, cron: String, zone: String) -> RoutineSchedule {
    RoutineSchedule {
        cron,
        timezone: zone,
        starts: base.and_then(|s| s.starts),
        ends: base.and_then(|s| s.ends),
        max: base.and_then(|s| s.max),
    }
}

fn write_options(options: &mut BTreeMap<String, Value>, draft: &RoutineDraft, named: &[String]) {
    let cloud = (draft.location == FormLocation::Cloud).then(|| Value::from(CLOUD));
    set_option(options, LOCATION, cloud);
    let inputs: serde_json::Map<String, Value> = draft
        .inputs
        .iter()
        .map(|(k, v)| (k.clone(), Value::from(v.clone())))
        .collect();
    set_option(
        options,
        INPUTS,
        (!inputs.is_empty()).then(|| Value::Object(inputs)),
    );
    let outputs: Vec<Value> = draft.outputs.iter().cloned().map(Value::from).collect();
    set_option(
        options,
        OUTPUTS,
        (!outputs.is_empty()).then(|| Value::Array(outputs)),
    );
    let mut variables = pairs(options.get(VARIABLES));
    variables.retain(|(_, name)| draft.credentials.contains(name));
    for name in draft.credentials.iter().filter(|n| !named.contains(n)) {
        if !variables.iter().any(|(_, held)| held == name) {
            variables.push((variable_of(name), name.clone()));
        }
    }
    let map: serde_json::Map<String, Value> = variables
        .into_iter()
        .map(|(k, v)| (k, Value::from(v)))
        .collect();
    set_option(
        options,
        VARIABLES,
        (!map.is_empty()).then(|| Value::Object(map)),
    );
}

// Why: the environment variable a granted credential is handed to the run
// under: its name in upper case, every other character an underscore.
fn variable_of(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}

// Why: the names the definition holds other than as variables (the
// repository's access and the MCP servers'), which the form does not edit.
fn fixed_names(definition: &RoutineDefinition) -> Vec<String> {
    let variables: Vec<String> = pairs(definition.options.get(VARIABLES))
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    credential_refs(definition)
        .into_iter()
        .map(|r| r.name.as_str().to_owned())
        .filter(|name| !variables.contains(name))
        .collect()
}

#[must_use]
pub(super) fn definition_of(
    draft: &RoutineDraft,
    base: Option<&RoutineDefinition>,
) -> RoutineDefinition {
    let mut definition = base.cloned().unwrap_or_else(blank);
    let named = fixed_names(&definition);
    draft.name.trim().clone_into(&mut definition.name);
    definition.instructions = instructions(&definition.instructions, draft.prompt.clone());
    definition.agent.clone_from(&draft.agent);
    definition.model.clone_from(&draft.model);
    definition.enabled = draft.enabled;
    let base_schedule = definition.schedule.take();
    definition.once = None;
    match &draft.when {
        RoutineWhen::Manual => {},
        RoutineWhen::Cron { cron, zone } => {
            definition.schedule = Some(schedule_of(
                base_schedule.as_ref(),
                cron.clone(),
                zone.clone(),
            ));
        },
        RoutineWhen::Once { at, .. } => {
            definition.once = Some(RoutineOnce {
                at: at.timestamp_millis(),
            });
        },
    }
    write_options(&mut definition.options, draft, &named);
    definition
}

const fn cron_words(problem: CronProblem) -> W {
    match problem {
        CronProblem::Count => W::CronCount,
        CronProblem::Minute => W::CronMinute,
        CronProblem::Hour => W::CronHour,
        CronProblem::Day => W::CronDay,
        CronProblem::Month => W::CronMonth,
        CronProblem::Weekday => W::CronWeekday,
        CronProblem::Never => W::CronNever,
    }
}

// Why: core's reading of the schedule is the one the clock runs by, so a
// save the form let through is checked by it once more before it is kept.
#[must_use]
pub(super) fn schedule_words(definition: &RoutineDefinition) -> Option<W> {
    let schedule = definition.schedule.as_ref()?;
    if let Some(problem) = cron_problem(&schedule.cron) {
        return Some(cron_words(problem));
    }
    ZonedCron::from_schedule(schedule).err().map(|_| W::Zone)
}

// Why: a credential granted to a routine is named in its definition: a git
// token as the repository's access when none is set, any other secret as
// an environment variable. A server's credential needs its server, which
// only the form names.
pub(super) fn grant(
    definition: &RoutineDefinition,
    name: &str,
    kind: RoutineCredentialKind,
) -> Result<RoutineDefinition, ScheduledProblem> {
    let mut granted = definition.clone();
    if credential_refs(definition)
        .iter()
        .any(|r| r.name.as_str() == name)
    {
        return Ok(granted);
    }
    match kind {
        RoutineCredentialKind::GitToken if definition.option_str(ACCESS).is_none() => {
            granted
                .options
                .insert(ACCESS.to_owned(), Value::from(name.to_owned()));
        },
        RoutineCredentialKind::GitToken | RoutineCredentialKind::Generic => {
            let mut variables = pairs(granted.options.get(VARIABLES));
            variables.push((variable_of(name), name.to_owned()));
            let map: serde_json::Map<String, Value> = variables
                .into_iter()
                .map(|(k, v)| (k, Value::from(v)))
                .collect();
            granted
                .options
                .insert(VARIABLES.to_owned(), Value::Object(map));
        },
        RoutineCredentialKind::McpToken | RoutineCredentialKind::McpUrl => {
            return Err(ScheduledProblem::GrantKind);
        },
    }
    Ok(granted)
}
