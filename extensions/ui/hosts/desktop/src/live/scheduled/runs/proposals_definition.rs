//! A routine proposal as the routine it creates or changes: every field the
//! proposal carries, with the name and instructions the person edited on the
//! card winning over the agent's.

use std::collections::BTreeMap;

use serde::Serialize;
use systemprompt_routines::clock::parse_once;
use systemprompt_routines::model::{
    ChatCloudConnector, ChatNotify, ChatPermissions, ChatProposal, ChatRepeat, ChatWhere, JsNumber,
    OpenFields, RoutineCheck, RoutineDefinition, RoutineEvent, RoutineInstructions, RoutineOnce,
    RoutineRetry, RoutineSchedule,
};

use super::super::convert::CLOUD;

// Why: what a proposal leaves unsaid runs where the device's clock says.
const ZONE: &str = "UTC";

fn some<T: Clone>(value: Option<&Option<T>>) -> Option<T> {
    value.and_then(Option::as_ref).cloned()
}

pub(super) fn whole(number: &JsNumber) -> Option<u32> {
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

// Why: the options a proposal fills, under the keys core's backends read.
#[derive(Serialize)]
struct ProposalOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    location: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    permissions: Option<ChatPermissions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    folder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    connectors: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    repository: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    access: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    servers: Option<Vec<ChatCloudConnector>>,
    #[serde(rename = "envCredentials", skip_serializing_if = "Option::is_none")]
    variables: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    notify: Option<ChatNotify>,
}

fn options_of(proposal: &ChatProposal) -> ProposalOptions {
    let farm = some(proposal.r#where.as_ref()) == Some(ChatWhere::Farm);
    ProposalOptions {
        location: farm.then_some(CLOUD),
        permissions: some(proposal.permissions.as_ref()),
        folder: some(proposal.folder.as_ref()),
        connectors: some(proposal.connectors.as_ref()),
        repository: some(proposal.repository.as_ref()),
        branch: some(proposal.branch.as_ref()),
        access: some(proposal.repository_credential.as_ref()),
        servers: some(proposal.cloud_connectors.as_ref()),
        variables: some(proposal.secrets.as_ref())
            .filter(|s| !s.is_empty())
            .map(|secrets| {
                secrets
                    .into_iter()
                    .map(|s| (s.variable, s.credential))
                    .collect()
            }),
        notify: some(proposal.notify.as_ref()),
    }
}

fn write_options(definition: &mut RoutineDefinition, proposal: &ChatProposal) {
    match serde_json::to_value(options_of(proposal)) {
        Ok(serde_json::Value::Object(map)) => definition.options.extend(map),
        Ok(_) => tracing::warn!("the proposal's options are not an object"),
        Err(error) => tracing::warn!(%error, "the proposal's options were not written"),
    }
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
    let mut definition = RoutineDefinition {
        name: name.unwrap_or_else(|| proposal.name.clone()),
        instructions,
        agent: None,
        model: None,
        schedule: schedule_of(proposal).filter(|_| timed),
        enabled: true,
        options: BTreeMap::new(),
        template: None,
        once,
        event,
        check: some(proposal.check.as_ref()).map(|command| RoutineCheck { command }),
        retry: retry_of(proposal),
        extra: OpenFields::new(),
    };
    write_options(&mut definition, proposal);
    definition
}
