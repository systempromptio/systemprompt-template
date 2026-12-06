//! One live step of a kept artifact through the fork's broker: declare the
//! island's manifest, decide a connector, refresh (a call with no approval
//! first; on `approval_required` the pressed refresh approves and calls in one
//! step), refresh on its own (the no-approval call only; unserved, the row
//! stays stale), or run an action's tool with exactly the input the sheet
//! showed. A result is projected at the binding and never written back. Every
//! step names the conversation's owned context; with none, nothing is sent.

use std::sync::Arc;

use chrono::Utc;
// JSON: MCP-protocol boundary, a tool's input and result are schema-less.
use serde_json::Value;
use systemprompt_artifact_wire::{Binding, data_owned, project_binding};
use systemprompt_mobile_app::artifacts::LiveBroker;
use systemprompt_ui_sections::artifact::{ArtifactAnswer, LiveRefusal, Stamp};
use systemprompt_ui_sections::row::RowRef;

use super::super::Inner;
use super::{ArtifactCall, answer, broker, convert, heard_read, refusal};

fn refused(inner: &Inner, id: RowRef, refusal: LiveRefusal) {
    answer(inner, ArtifactAnswer::LiveRefused { id, refusal });
}

fn stamp() -> Stamp {
    let now = Utc::now();
    Stamp {
        at_ms: now.timestamp_millis(),
        shown: crate::clock::absolute(now),
    }
}

// JSON: an MCP tool result, whose shape is the tool's own.
fn refreshed(result: &Value, binding: &Binding, id: RowRef) -> ArtifactAnswer {
    let data = data_owned(result);
    let projected = project_binding(&data, binding);
    let missing = projected.missing.into_iter().map(|m| m.path).collect();
    match projected.body {
        Some(body) => ArtifactAnswer::Refreshed {
            id,
            body: convert::wire_body(&body),
            stamp: stamp(),
            missing,
        },
        None => ArtifactAnswer::LiveRefused {
            id,
            refusal: LiveRefusal::ToolError,
        },
    }
}

async fn declare(
    inner: &Inner,
    broker: &LiveBroker,
    (id, document): (RowRef, String),
    capabilities: &str,
    context: Option<&str>,
) {
    let Ok(capabilities) = serde_json::from_str::<Value>(capabilities) else {
        return refused(inner, id, LiveRefusal::Invalid);
    };
    let view = match broker.declare(&document, capabilities, context).await {
        Ok(view) => view,
        Err(fault) => return refused(inner, id, refusal(&fault)),
    };
    let declared = view.get("declared").and_then(Value::as_bool) == Some(true);
    if !declared {
        return refused(inner, id, LiveRefusal::NotDeclared);
    }
    answer(inner, ArtifactAnswer::Declared(id.clone()));
    let view = match broker.manifest(&document, context).await {
        Ok(view) => view,
        Err(fault) => return refused(inner, id, refusal(&fault)),
    };
    let Ok(view) = serde_json::from_value(view) else {
        return refused(inner, id, LiveRefusal::Invalid);
    };
    let permissions = match broker.permissions(&document, context).await {
        Ok(permissions) => permissions,
        Err(fault) => return refused(inner, id, refusal(&fault)),
    };
    let Ok(permissions) = serde_json::from_value(permissions) else {
        return refused(inner, id, LiveRefusal::Invalid);
    };
    heard_read(inner, id, document, (view, Some(permissions)));
}

async fn refresh(
    inner: &Inner,
    broker: &LiveBroker,
    (id, document, binding): (RowRef, &str, &str),
    context: Option<&str>,
) {
    let Ok(binding) = serde_json::from_str::<Binding>(binding) else {
        return refused(inner, id, LiveRefusal::Invalid);
    };
    let called = broker
        .read_or_approve(
            document,
            (&binding.server, &binding.tool, binding.input.clone()),
            context,
        )
        .await;
    match called {
        Ok(result) => answer(inner, refreshed(&result, &binding, id)),
        Err(fault) => refused(inner, id, refusal(&fault)),
    }
}

async fn auto_refresh(
    inner: &Inner,
    broker: &LiveBroker,
    (id, document, binding): (RowRef, &str, &str),
    context: Option<&str>,
) {
    let Ok(binding) = serde_json::from_str::<Binding>(binding) else {
        return answer(inner, ArtifactAnswer::Aged(id));
    };
    let called = broker
        .call(
            document,
            (&binding.server, &binding.tool, binding.input.clone()),
            context,
        )
        .await;
    match called {
        Ok(result) => answer(inner, refreshed(&result, &binding, id)),
        Err(_unserved) => answer(inner, ArtifactAnswer::Aged(id)),
    }
}

async fn run_action(
    inner: &Inner,
    broker: &LiveBroker,
    (id, action): (RowRef, String),
    (document, server, tool, input): (&str, &str, &str, &str),
    context: Option<&str>,
) {
    let Ok(input) = serde_json::from_str::<Value>(input) else {
        return refused(inner, id, LiveRefusal::Invalid);
    };
    match broker
        .approve_and_call(document, (server, tool, input), context)
        .await
    {
        Ok(_result) => answer(inner, ArtifactAnswer::ActionRan { id, action }),
        Err(fault) => refused(inner, id, refusal(&fault)),
    }
}

async fn consent(
    inner: &Inner,
    broker: &LiveBroker,
    (id, document): (RowRef, &str),
    (server, allow): (&str, bool),
    context: Option<&str>,
) {
    match broker.decide(document, (server, allow), context).await {
        Ok(_permissions) => answer(inner, ArtifactAnswer::Consented { id, granted: allow }),
        Err(fault) => refused(inner, id, refusal(&fault)),
    }
}

pub(super) async fn run(inner: &Arc<Inner>, call: ArtifactCall) {
    let id = match &call {
        ArtifactCall::Declare { id, .. }
        | ArtifactCall::Consent { id, .. }
        | ArtifactCall::Refresh { id, .. }
        | ArtifactCall::AutoRefresh { id, .. }
        | ArtifactCall::Run { id, .. }
        | ArtifactCall::Write { id, .. } => id.clone(),
        ArtifactCall::List(_) => return,
    };
    let auto = matches!(call, ArtifactCall::AutoRefresh { .. });
    let broker = match broker(inner) {
        Ok(broker) => broker,
        Err(_unserved) if auto => return answer(inner, ArtifactAnswer::Aged(id)),
        Err(fault) => return refused(inner, id, refusal(&fault)),
    };
    dispatch(inner, &broker, id, call).await;
}

async fn dispatch(inner: &Inner, broker: &LiveBroker, id: RowRef, call: ArtifactCall) {
    match call {
        ArtifactCall::Declare {
            document,
            capabilities,
            context,
            ..
        } => {
            declare(
                inner,
                broker,
                (id, document),
                &capabilities,
                context.as_deref(),
            )
            .await;
        },
        ArtifactCall::Consent {
            document,
            server,
            allow,
            context,
            ..
        } => {
            consent(
                inner,
                broker,
                (id, &document),
                (&server, allow),
                context.as_deref(),
            )
            .await;
        },
        ArtifactCall::Refresh {
            document,
            binding,
            context,
            ..
        } => {
            refresh(inner, broker, (id, &document, &binding), context.as_deref()).await;
        },
        ArtifactCall::AutoRefresh {
            document,
            binding,
            context,
            ..
        } => {
            auto_refresh(inner, broker, (id, &document, &binding), context.as_deref()).await;
        },
        ArtifactCall::Run {
            document,
            action,
            server,
            tool,
            input,
            context,
            ..
        } => {
            let action = (id, action);
            run_action(
                inner,
                broker,
                action,
                (&document, &server, &tool, &input),
                context.as_deref(),
            )
            .await;
        },
        ArtifactCall::List(_) | ArtifactCall::Write { .. } => {},
    }
}
