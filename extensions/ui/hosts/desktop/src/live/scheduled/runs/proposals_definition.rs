//! A routine proposal as the routine it creates or changes: every field the
//! proposal carries, with the name and instructions the person edited on the
//! card winning over the agent's.

use std::collections::BTreeMap;

use serde_json::{Map, Value};
use systemprompt_routines::clock::parse_once;
use systemprompt_routines::model::{
    ChatNotify, ChatPermissions, ChatProposal, ChatRepeat, ChatWhere, JsNumber, OpenFields,
    RoutineCheck, RoutineDefinition, RoutineEvent, RoutineInstructions, RoutineOnce, RoutineRetry,
    RoutineSchedule,
};

use super::super::convert::{CLOUD, LOCATION};

// Why: what a proposal leaves unsaid runs where the device's clock says.
const ZONE: &str = "UTC";
const PERMISSIONS: &str = "permissions";
const FOLDER: &str = "folder";
const CONNECTORS: &str = "connectors";
const REPOSITORY: &str = "repository";
const BRANCH: &str = "branch";
const ACCESS: &str = "access";
const SERVERS: &str = "servers";
const VARIABLES: &str = "envCredentials";
const NOTIFY: &str = "notify";

fn some<T: Clone>(value: Option<&Option<T>>) -> Option<T> {
    value.and_then(Option::as_ref).cloned()
}

fn whole(number: &JsNumber) -> Option<u32> {
    match number {
        JsNumber::Finite(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()),
        JsNumber::NonFinite(_) => None,
    }
}

fn days_of(proposal: &ChatProposal) -> String {
    let days: Vec<String> = some(proposal.days.as_ref())
        .unwrap_or_default()
        .iter()
        .filter_map(whole)
        .filter(|day| *day <= 6)
        .map(|day| day.to_string())
        .collect();
    if days.is_empty() {
        "1".to_owned()
    } else {
        days.join(",")
    }
}

fn cron_of(proposal: &ChatProposal) -> Option<String> {
    if proposal.repeat == ChatRepeat::Cron {
        return some(proposal.cron.as_ref());
    }
    let time = some(proposal.time.as_ref()).unwrap_or_default();
    let (hour, minute) = time.split_once(':').unwrap_or(("9", "0"));
    let (hour, minute) = (hour.trim(), minute.trim());
    let day = some(proposal.day.as_ref())
        .as_ref()
        .and_then(whole)
        .unwrap_or(1);
    let fields = match proposal.repeat {
        ChatRepeat::Manual | ChatRepeat::Cron => return None,
        ChatRepeat::Daily => "* * *".to_owned(),
        ChatRepeat::Weekdays => "* * 1-5".to_owned(),
        ChatRepeat::Weekly => format!("* * {}", days_of(proposal)),
        ChatRepeat::Monthly => format!("{day} * *"),
    };
    Some(format!("{minute} {hour} {fields}"))
}

fn zone_of(proposal: &ChatProposal) -> String {
    some(proposal.timezone.as_ref()).unwrap_or_else(|| ZONE.to_owned())
}

fn schedule_of(proposal: &ChatProposal) -> Option<RoutineSchedule> {
    Some(RoutineSchedule {
        cron: cron_of(proposal)?,
        timezone: zone_of(proposal),
        starts: None,
        ends: None,
        max: None,
    })
}

fn retry_of(proposal: &ChatProposal) -> Option<RoutineRetry> {
    let retry = some(proposal.retry.as_ref())?;
    Some(RoutineRetry {
        attempts: whole(&retry.attempts)?,
        minutes: whole(&retry.minutes)?,
    })
}

fn text_option(options: &mut BTreeMap<String, Value>, key: &str, value: Option<String>) {
    if let Some(value) = value {
        options.insert(key.to_owned(), Value::from(value));
    }
}

fn options_of(proposal: &ChatProposal) -> BTreeMap<String, Value> {
    let mut options = BTreeMap::new();
    if some(proposal.r#where.as_ref()) == Some(ChatWhere::Farm) {
        options.insert(LOCATION.to_owned(), Value::from(CLOUD));
    }
    let permissions = some(proposal.permissions.as_ref()).map(|p| match p {
        ChatPermissions::Ask => "ask".to_owned(),
        ChatPermissions::Bypass => "bypass".to_owned(),
    });
    text_option(&mut options, PERMISSIONS, permissions);
    text_option(&mut options, FOLDER, some(proposal.folder.as_ref()));
    text_option(&mut options, REPOSITORY, some(proposal.repository.as_ref()));
    text_option(&mut options, BRANCH, some(proposal.branch.as_ref()));
    text_option(
        &mut options,
        ACCESS,
        some(proposal.repository_credential.as_ref()),
    );
    let notify = some(proposal.notify.as_ref()).map(|n| match n {
        ChatNotify::Failures => "failures".to_owned(),
        ChatNotify::Every => "every".to_owned(),
        ChatNotify::Never => "never".to_owned(),
    });
    text_option(&mut options, NOTIFY, notify);
    if let Some(connectors) = some(proposal.connectors.as_ref()) {
        options.insert(CONNECTORS.to_owned(), Value::from(connectors));
    }
    if let Some(servers) = some(proposal.cloud_connectors.as_ref()) {
        match serde_json::to_value(servers) {
            Ok(value) => {
                options.insert(SERVERS.to_owned(), value);
            },
            Err(error) => tracing::warn!(%error, "the proposal's servers were not written"),
        }
    }
    if let Some(secrets) = some(proposal.secrets.as_ref()).filter(|s| !s.is_empty()) {
        let map: Map<String, Value> = secrets
            .into_iter()
            .map(|s| (s.variable, Value::from(s.credential)))
            .collect();
        options.insert(VARIABLES.to_owned(), Value::Object(map));
    }
    options
}

#[must_use]
pub(super) fn definition_of(
    proposal: &ChatProposal,
    (name, instructions): (Option<String>, Option<String>),
    now: i64,
) -> RoutineDefinition {
    let text = instructions
        .or_else(|| some(proposal.instructions.as_ref()))
        .unwrap_or_default();
    let instructions = some(proposal.command.as_ref())
        .map_or(RoutineInstructions::Prompt { text }, |command| {
            RoutineInstructions::Command { command }
        });
    let once = some(proposal.once.as_ref())
        .and_then(|at| parse_once(&at, &zone_of(proposal), now))
        .map(|at| RoutineOnce { at });
    let event = some(proposal.event.as_ref()).map(|event| RoutineEvent {
        server: event.server,
        event: event.event,
        args: event.args.flatten(),
    });
    let timed = once.is_none() && event.is_none();
    RoutineDefinition {
        name: name.unwrap_or_else(|| proposal.name.clone()),
        instructions,
        agent: None,
        model: None,
        schedule: schedule_of(proposal).filter(|_| timed),
        enabled: true,
        options: options_of(proposal),
        template: None,
        once,
        event,
        check: some(proposal.check.as_ref()).map(|command| RoutineCheck { command }),
        retry: retry_of(proposal),
        extra: OpenFields::new(),
    }
}
