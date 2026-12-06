//! The page runtime's requests (`window.governance`) answered: the instance
//! does not serve the runtime yet, so this window serves none of it.

use serde::Serialize;

use super::router::{BUDGET_MS, PROTOCOL, RuntimeMessage};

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
    served: Option<[&'static str; 0]>,
    #[serde(rename = "budgetMs", skip_serializing_if = "Option::is_none")]
    budget_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<RuntimeError>,
}

pub(crate) const WITHHELD: &str = "withheld";

// Why: the page runtime is not served by the instance yet, so nothing it
// asks is served here: hello is welcomed with no namespaces and each request
// is withheld, viewer and the directory among them.
#[must_use]
pub(crate) fn runtime(message: RuntimeMessage) -> Option<String> {
    let reply = match message {
        RuntimeMessage::Hello => RuntimeReply {
            governance: PROTOCOL,
            kind: "welcome",
            id: None,
            served: Some([]),
            budget_ms: Some(BUDGET_MS),
            error: None,
        },
        RuntimeMessage::Request { id } => RuntimeReply {
            governance: PROTOCOL,
            kind: "reply",
            id: Some(id),
            served: None,
            budget_ms: None,
            error: Some(RuntimeError {
                code: WITHHELD,
                message: "this window does not serve the page runtime",
            }),
        },
        RuntimeMessage::Cancel { .. } => return None,
    };
    serde_json::to_string(&reply).ok()
}
