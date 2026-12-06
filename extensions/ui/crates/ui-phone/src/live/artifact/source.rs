//! What the section is told about a kept document's live side: its source
//! (the server, its shown name, the tools and whether the server's manifest
//! matches the island), the viewer's consent, the actions it proposes, and a
//! broker refusal's code in the section's words. The desktop reads the same.

// JSON: MCP-protocol boundary, an action's input is schema-less.
use serde_json::Value;
use systemprompt_artifact_wire::{self as wire, ActionRun, KeptArtifact};
use systemprompt_models::documents::live_pages::{
    ConsentState, LivePageCode, LivePageManifestView, LivePagePermissions,
};
use systemprompt_ui_sections::artifact::{
    ActionKind, Consent, Declared, LiveAction, LiveRefusal, LiveSource,
};

fn shown_name(
    server: &str,
    view: Option<&LivePageManifestView>,
    permissions: Option<&LivePagePermissions>,
) -> String {
    view.map(|v| v.servers.as_slice())
        .into_iter()
        .chain(permissions.map(|p| p.servers.as_slice()))
        .flatten()
        .find(|s| s.id.as_str() == server)
        .map_or_else(|| server.to_owned(), |s| s.name.clone())
}

// Why: the server's manifest is the truth; it matches only when it holds
// exactly what the island would declare.
#[must_use]
pub(crate) fn declared(island: &KeptArtifact, view: Option<&LivePageManifestView>) -> Declared {
    let Some(view) = view else {
        return Declared::Unknown;
    };
    let stored = view
        .capabilities
        .as_ref()
        .and_then(|c| serde_json::to_value(c).ok());
    if view.declared && stored.as_ref() == Some(&wire::manifest(island)) {
        Declared::Confirmed
    } else {
        Declared::Proposed
    }
}

#[must_use]
pub(crate) fn source(
    island: &KeptArtifact,
    view: Option<&LivePageManifestView>,
    permissions: Option<&LivePagePermissions>,
) -> Option<LiveSource> {
    let found = wire::capabilities(island);
    let first = island
        .binding
        .as_ref()
        .map(|b| b.server.clone())
        .or_else(|| found.servers.first().map(|s| s.server.clone()))?;
    let tools = found
        .servers
        .iter()
        .find(|s| s.server == first)
        .map(|s| s.tools.clone())
        .unwrap_or_default();
    Some(LiveSource {
        server_name: shown_name(&first, view, permissions),
        server: first,
        tools,
        declared: declared(island, view),
    })
}

#[must_use]
pub(crate) fn consent(
    source: Option<&LiveSource>,
    permissions: Option<&LivePagePermissions>,
) -> Consent {
    let (Some(source), Some(permissions)) = (source, permissions) else {
        return Consent::Unknown;
    };
    match permissions.states.get(&format!("mcp:{}", source.server)) {
        Some(ConsentState::Granted) => Consent::Granted,
        Some(ConsentState::Denied) => Consent::Denied,
        Some(ConsentState::Prompt) if source.declared == Declared::Confirmed => Consent::Asking,
        Some(ConsentState::Prompt) | None => Consent::Unknown,
    }
}

// JSON: a tool input, shown as JSON text so a newline or a "name: value"
// inside a string cannot pass for another line of the dock row.
fn shown(value: &Value) -> String {
    value.to_string()
}

#[must_use]
pub(crate) fn actions(
    island: &KeptArtifact,
    view: Option<&LivePageManifestView>,
    permissions: Option<&LivePagePermissions>,
) -> Vec<LiveAction> {
    island
        .actions
        .iter()
        .map(|a| LiveAction {
            id: a.id.clone(),
            label: a.label.clone(),
            kind: match &a.run {
                ActionRun::Tool {
                    server,
                    tool,
                    input,
                } => ActionKind::Tool {
                    server_name: shown_name(server, view, permissions),
                    server: server.clone(),
                    tool: tool.clone(),
                    summary: input.as_object().map_or_else(
                        || vec![(String::new(), shown(input))],
                        |m| m.iter().map(|(k, v)| (k.clone(), shown(v))).collect(),
                    ),
                    input: input.to_string(),
                },
                ActionRun::Prompt { text } => ActionKind::Prompt { text: text.clone() },
            },
        })
        .collect()
}

// Why: the fork's broker hands the refusal's error key as text; a key this
// build does not know reads as a plain failure.
#[must_use]
pub(crate) fn code(key: &str) -> LiveRefusal {
    let Ok(code) = serde_json::from_value::<LivePageCode>(Value::String(key.to_owned())) else {
        return LiveRefusal::Failed;
    };
    match code {
        LivePageCode::Reauth => LiveRefusal::Reauth,
        LivePageCode::NeedsReauth => LiveRefusal::NeedsReauth,
        LivePageCode::ServerNotConnected => LiveRefusal::NotConnected,
        LivePageCode::BlockedByPolicy => LiveRefusal::BlockedByPolicy,
        LivePageCode::ApprovalRequired => LiveRefusal::ApprovalRequired,
        LivePageCode::ToolError => LiveRefusal::ToolError,
        LivePageCode::ServerUnavailable => LiveRefusal::Unavailable,
        LivePageCode::NotInManifest => LiveRefusal::NotInManifest,
        LivePageCode::NotDeclared => LiveRefusal::NotDeclared,
        LivePageCode::NotWriter => LiveRefusal::NotWriter,
        LivePageCode::Conflict => LiveRefusal::Conflict,
        LivePageCode::TooLarge => LiveRefusal::TooLarge,
        LivePageCode::InvalidContent | LivePageCode::BadRequest => LiveRefusal::Invalid,
        LivePageCode::NotFound | LivePageCode::Internal => LiveRefusal::Failed,
    }
}
