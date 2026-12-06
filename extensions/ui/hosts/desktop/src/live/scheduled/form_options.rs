//! The routine form's options read from core's definition and written back
//! under the keys core's routine tools name: the folder a local task works
//! in, its permissions and notifications, the MCP servers it connects to,
//! the secrets it gets as variables, the cloud's repository, ref and size,
//! and the retry policy. The check and the event trigger are read to be
//! shown but not written: this window does not run them yet.

use std::collections::BTreeMap;

use serde_json::{Map, Value};
use systemprompt_routines::model::{RoutineDefinition, RoutineRetry};
use systemprompt_ui_views::scheduled::form::{
    CloudSize, DraftConnector, DraftOptions, DraftRetry, FieldValue, Notify, OptionChoices,
    Permission,
};

use super::convert::variable_of;

const FOLDER: &str = "folder";
const PERMISSIONS: &str = "permissions";
const BYPASS: &str = "bypass";
const NOTIFY: &str = "notify";
const SERVERS: &str = "servers";
const VARIABLES: &str = "envCredentials";
const SIZE: &str = "size";
const LARGE: &str = "large";
const REPOSITORY: &str = "repository";
const BRANCH: &str = "branch";
// Why: the most connectors one farm task takes, and a ceiling on variables
// so a row list stays readable; the farm refuses more than it takes.
const CONNECTORS_MAX: usize = 5;
const VARIABLES_MAX: usize = 20;

fn text(definition: &RoutineDefinition, key: &str) -> Option<String> {
    definition.option_str(key).map(str::to_owned)
}

// JSON: core's routine definition keeps its options as a free-form JSON map.
fn put(definition: &mut RoutineDefinition, key: &str, value: Option<Value>) {
    if let Some(value) = value {
        definition.options.insert(key.to_owned(), value);
    } else {
        definition.options.remove(key);
    }
}

// JSON: core's routine definition keeps its options as a free-form JSON map.
fn field(row: &Map<String, Value>, key: &str) -> Option<String> {
    row.get(key).and_then(Value::as_str).map(str::to_owned)
}

// JSON: core's routine definition keeps its options as a free-form JSON map.
fn connectors_of(value: Option<&Value>) -> Vec<DraftConnector> {
    value
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_object)
                .map(|row| DraftConnector {
                    name: field(row, "name").unwrap_or_default(),
                    url: field(row, "url"),
                    header: field(row, "header"),
                    credential: field(row, "credential").unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default()
}

// JSON: core's routine definition keeps its options as a free-form JSON map.
fn server(row: &DraftConnector) -> Value {
    let mut out = Map::new();
    out.insert("name".to_owned(), Value::from(row.name.as_str()));
    out.insert(
        "credential".to_owned(),
        Value::from(row.credential.as_str()),
    );
    if let Some(url) = &row.url {
        out.insert("url".to_owned(), Value::from(url.as_str()));
    }
    if let Some(header) = &row.header {
        out.insert("header".to_owned(), Value::from(header.as_str()));
    }
    Value::Object(out)
}

// JSON: core's routine definition keeps its options as a free-form JSON map.
fn held_variables(definition: &RoutineDefinition) -> Map<String, Value> {
    definition
        .options
        .get(VARIABLES)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

// Why: the variables the person named; one named after its credential is
// the credential's own grant, which the form shows as attached instead.
fn variables_of(definition: &RoutineDefinition) -> Vec<(String, String)> {
    held_variables(definition)
        .into_iter()
        .filter_map(|(name, held)| held.as_str().map(|c| (name.clone(), c.to_owned())))
        .filter(|(name, credential)| *name != variable_of(credential))
        .collect()
}

#[must_use]
pub(super) fn read(definition: &RoutineDefinition) -> DraftOptions {
    let notify = match definition.option_str(NOTIFY) {
        Some("every") => Notify::Every,
        Some("never") => Notify::Never,
        _ => Notify::Failures,
    };
    DraftOptions {
        folder: text(definition, FOLDER),
        permission: if definition.option_str(PERMISSIONS) == Some(BYPASS) {
            Permission::Bypass
        } else {
            Permission::Ask
        },
        notify,
        connectors: connectors_of(definition.options.get(SERVERS)),
        variables: variables_of(definition),
        size: if definition.option_str(SIZE) == Some(LARGE) {
            CloudSize::Large
        } else {
            CloudSize::Standard
        },
        repository: text(definition, REPOSITORY),
        branch: text(definition, BRANCH),
        retry: definition.retry.map(|r| DraftRetry {
            attempts: r.attempts,
            minutes: r.minutes,
        }),
        check: definition.check.as_ref().map(|c| c.command.clone()),
        event: definition
            .event
            .as_ref()
            .map(|e| (e.server.clone(), e.event.clone())),
        values: BTreeMap::new(),
    }
}

// Why: a default (ask, notify on failures, standard) is stored as no key,
// as core's tools read a missing one.
pub(super) fn write(definition: &mut RoutineDefinition, options: &DraftOptions) {
    put(
        definition,
        FOLDER,
        options.folder.clone().map(Value::String),
    );
    let bypass = options.permission == Permission::Bypass;
    put(definition, PERMISSIONS, bypass.then(|| Value::from(BYPASS)));
    let notify = match options.notify {
        Notify::Every => Some("every"),
        Notify::Never => Some("never"),
        Notify::Failures => None,
    };
    put(definition, NOTIFY, notify.map(Value::from));
    let servers = options.connectors.iter().map(server).collect::<Vec<_>>();
    put(
        definition,
        SERVERS,
        (!servers.is_empty()).then_some(Value::Array(servers)),
    );
    let large = options.size == CloudSize::Large;
    put(definition, SIZE, large.then(|| Value::from(LARGE)));
    put(
        definition,
        REPOSITORY,
        options.repository.clone().map(Value::String),
    );
    put(
        definition,
        BRANCH,
        options.branch.clone().map(Value::String),
    );
    definition.retry = options.retry.map(|r| RoutineRetry {
        attempts: r.attempts,
        minutes: r.minutes,
    });
    let mut variables = held_variables(definition);
    variables.retain(|name, held| held.as_str().is_some_and(|c| *name == variable_of(c)));
    for (name, credential) in &options.variables {
        variables.insert(name.clone(), Value::from(credential.as_str()));
    }
    put(
        definition,
        VARIABLES,
        (!variables.is_empty()).then_some(Value::Object(variables)),
    );
    for (key, value) in &options.values {
        let value = match value {
            FieldValue::Text(text) => Value::from(text.as_str()),
            FieldValue::On(on) => Value::Bool(*on),
        };
        definition.options.insert(key.clone(), value);
    }
}

// Why: this window opens the system's folder dialog; the cloud does not
// offer Large yet (the farm names no size that fits a tenant); checks and
// event triggers are not run here (core's runner refuses a command and
// subscribes to no event); core declares no backend fields of its own.
#[must_use]
pub(super) const fn choices(secrets: Vec<String>) -> OptionChoices {
    OptionChoices {
        served: true,
        folder: true,
        large: false,
        connectors_max: CONNECTORS_MAX,
        variables_max: VARIABLES_MAX,
        secrets,
        check: false,
        event: false,
        fields: Vec::new(),
    }
}
