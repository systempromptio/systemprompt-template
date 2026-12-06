//! The page runtime's requests (`window.governance`, governance-live/1)
//! answered from what the window holds (dynapps `bridge.js`): hello is
//! welcomed with the namespaces served, `permissions.state` and the `user`
//! capability are read from the viewer's permissions, `artifact.publish`
//! writes the page as a new version through the instance ([`super::publish`]),
//! and any other request is withheld.

use std::collections::BTreeMap;

use serde::Serialize;
use systemprompt_models::documents::live_pages::{ConsentState, LivePagePermissions, UserScope};

use super::super::super::super::LiveApp;
use super::flow::{declared, desk};
use super::router::{BUDGET_MS, PROTOCOL, RuntimeAsk, RuntimeMessage};

#[derive(Serialize)]
struct RuntimeError {
    code: &'static str,
    message: &'static str,
}

#[derive(Serialize)]
struct RuntimeReply {
    governance: &'static str,
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    served: Option<Vec<&'static str>>,
    #[serde(rename = "budgetMs", skip_serializing_if = "Option::is_none")]
    budget_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<RuntimeResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<RuntimeError>,
}

#[derive(Serialize)]
#[serde(untagged)]
pub(super) enum RuntimeResult {
    Flag(bool),
    Word(&'static str),
    States(BTreeMap<String, &'static str>),
    Viewer(Viewer),
    Published { version: String },
}

#[derive(Serialize)]
pub(super) struct Viewer {
    id: Option<String>,
    name: String,
    email: Option<String>,
    #[serde(rename = "isOwner")]
    is_owner: bool,
    #[serde(rename = "canEdit")]
    can_edit: bool,
}

pub(crate) const WITHHELD: &str = "withheld";
const UNENCODED: &str = r#"{"code":"upstream_error","message":"the reply did not encode"}"#;

const fn base(kind: &'static str, id: Option<u64>) -> RuntimeReply {
    RuntimeReply {
        governance: PROTOCOL,
        kind,
        id,
        served: None,
        budget_ms: None,
        result: None,
        error: None,
    }
}

// Why: a reply that does not encode still settles the request: the page is
// told it failed, in governance-live/1's own error shape, rather than sent a
// message it cannot read and left waiting out its budget.
fn encoded(reply: &RuntimeReply) -> String {
    serde_json::to_string(reply).unwrap_or_else(|error| {
        tracing::error!(%error, kind = reply.kind, "a runtime reply did not encode");
        let id = reply
            .id
            .map_or_else(String::new, |id| format!(",\"id\":{id}"));
        let kind = reply.kind;
        let head = format!("\"governance\":\"{PROTOCOL}\",\"type\":\"{kind}\"{id}");
        format!("{{{head},\"error\":{UNENCODED}}}")
    })
}

#[must_use]
pub(super) fn answer(id: u64, result: RuntimeResult) -> String {
    let reply = RuntimeReply {
        result: Some(result),
        ..base("reply", Some(id))
    };
    encoded(&reply)
}

#[must_use]
pub(super) fn refuse(id: u64, code: &'static str, message: &'static str) -> String {
    let reply = RuntimeReply {
        error: Some(RuntimeError { code, message }),
        ..base("reply", Some(id))
    };
    encoded(&reply)
}

fn publishes(p: &LivePagePermissions) -> bool {
    p.capabilities.as_ref().is_some_and(|c| c.publishes())
}

// Why: a page learns of the viewer only what its `user` scopes declare.
fn scopes(p: &LivePagePermissions) -> Option<&[UserScope]> {
    p.capabilities
        .as_ref()
        .and_then(|c| c.user.as_ref())
        .map(|u| u.scopes.as_slice())
}

fn word(state: ConsentState) -> &'static str {
    match state {
        ConsentState::Prompt => "prompt",
        ConsentState::Granted => "granted",
        ConsentState::Denied => "denied",
    }
}

#[must_use]
pub(super) fn states(p: &LivePagePermissions) -> BTreeMap<String, &'static str> {
    let mut out: BTreeMap<String, &'static str> = p
        .states
        .iter()
        .map(|(scope, state)| (scope.clone(), word(*state)))
        .collect();
    out.insert("user".to_owned(), "granted");
    let each: Vec<Option<ConsentState>> = declared(p)
        .iter()
        .map(|(s, _)| p.states.get(&format!("mcp:{}", s.as_str())).copied())
        .collect();
    if !each.is_empty() {
        let all = if each.iter().all(|s| *s == Some(ConsentState::Granted)) {
            "granted"
        } else if each
            .iter()
            .any(|s| matches!(s, None | Some(ConsentState::Prompt)))
        {
            "prompt"
        } else {
            "denied"
        };
        out.insert("mcp".to_owned(), all);
    }
    out
}

#[must_use]
pub(super) fn me(p: &LivePagePermissions) -> Viewer {
    let allows = |scope: UserScope| scopes(p).is_some_and(|s| s.contains(&scope));
    let name = if allows(UserScope::Profile) {
        p.viewer.name.clone()
    } else {
        String::new()
    };
    Viewer {
        id: scopes(p).map(|_| p.viewer.id.as_str().to_owned()),
        name,
        email: p.viewer.email.clone().filter(|_| allows(UserScope::Email)),
        is_owner: p.viewer.owner,
        can_edit: p.writer,
    }
}

fn reply(p: Option<&LivePagePermissions>, id: u64, ask: &RuntimeAsk) -> String {
    let Some(p) = p else {
        return refuse(id, "unavailable", "the page's permissions are not read yet");
    };
    match ask {
        RuntimeAsk::Me => answer(id, RuntimeResult::Viewer(me(p))),
        RuntimeAsk::Can(capability) => answer(
            id,
            RuntimeResult::Flag(capability == "files.write" && p.writer && publishes(p)),
        ),
        RuntimeAsk::State(None) => answer(id, RuntimeResult::States(states(p))),
        RuntimeAsk::State(Some(name)) => answer(
            id,
            RuntimeResult::Word(states(p).remove(name).unwrap_or("unavailable")),
        ),
        RuntimeAsk::Publish(_) | RuntimeAsk::Other => {
            refuse(id, WITHHELD, "this window does not serve this request")
        },
    }
}

#[must_use]
pub(super) fn welcome(p: Option<&LivePagePermissions>) -> String {
    let mut served = vec!["permissions", "user"];
    if p.is_some_and(publishes) {
        served.push("artifact");
    }
    let reply = RuntimeReply {
        served: Some(served),
        budget_ms: Some(BUDGET_MS),
        ..base("welcome", None)
    };
    encoded(&reply)
}

pub(crate) fn serve(app: &mut LiveApp, message: RuntimeMessage) {
    let d = desk(app);
    let said = match message {
        RuntimeMessage::Hello => welcome(d.permissions.as_ref()),
        RuntimeMessage::Cancel { .. } => return,
        RuntimeMessage::Request {
            id,
            ask: RuntimeAsk::Publish(html),
        } => return super::publish::publish(app, id, html),
        RuntimeMessage::Request { id, ask } => {
            if ask == RuntimeAsk::Other {
                d.withheld = true;
            }
            reply(d.permissions.as_ref(), id, &ask)
        },
    };
    d.outbox.push(said);
}
