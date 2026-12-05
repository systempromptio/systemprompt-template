//! `artifact_bind`: check a proposed binding by running its tool once as
//! the person, then write it into the kept artifact marked undeclared.
//!
//! A path that names nothing writes nothing: the answer lists each such path
//! with the field names that do exist where the walk stopped.

use rmcp::ErrorData as McpError;
use systemprompt::models::RequestContext;
use systemprompt_artifact_wire::{
    Binding, Body, Freshness, KeptArtifact, Missing, Projection, capabilities, data_owned,
    project_binding,
};

use super::ArtifactsToolset;
use super::drive::{self, fault};
use super::source::source_call;
use super::tools::{BindInput, BoundOutput, CONFIRM_NOTE, Confirm};

pub(super) fn binding_of(input: &BindInput) -> Result<Binding, McpError> {
    let projection: Projection = serde_json::from_value(input.projection.clone())
        .map_err(|e| drive::unfit("the projection", &e))?;
    let freshness: Freshness = match &input.freshness {
        Some(value) => {
            serde_json::from_value(value.clone()).map_err(|e| drive::unfit("freshness", &e))?
        },
        None => Freshness::default(),
    };
    Ok(Binding {
        server: input.server.clone(),
        tool: input.tool.clone(),
        input: input.input.clone(),
        projection,
        freshness,
    })
}

pub(super) fn missing_text(tool: &str, missing: &[Missing]) -> String {
    let lines: Vec<String> = missing
        .iter()
        .map(|m| {
            if m.nearest.is_empty() {
                format!("`{}` (nothing to read there)", m.path)
            } else {
                format!("`{}` (fields there: {})", m.path, m.nearest.join(", "))
            }
        })
        .collect();
    format!(
        "Nothing was written. These paths name nothing in the result of {tool}: {}. \
         Fix the paths and call artifact_bind again.",
        lines.join("; ")
    )
}

pub(super) fn preview(body: &Body) -> String {
    match body {
        Body::Table { columns, rows } => {
            let names: Vec<&str> = columns.iter().map(|c| c.label.as_str()).collect();
            format!("{} rows, columns: {}", rows.len(), names.join(", "))
        },
        Body::List { items } => format!("{} items", items.len()),
        Body::Metrics { tiles } => format!("{} tiles", tiles.len()),
        Body::Chart { series, .. } => format!(
            "{} series, {} points",
            series.len(),
            series.iter().map(|s| s.points.len()).sum::<usize>()
        ),
        Body::Text { markdown } => format!("{} characters of text", markdown.chars().count()),
        other => format!("a {} body", other.kind_name()),
    }
}

pub(super) fn confirm_of(kept: &KeptArtifact) -> Confirm {
    let servers = capabilities(kept).servers;
    Confirm {
        server: servers
            .iter()
            .map(|s| s.server.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        tools: servers.into_iter().flat_map(|s| s.tools).collect(),
        note: CONFIRM_NOTE.to_owned(),
    }
}

pub(super) async fn bind(
    t: &ArtifactsToolset,
    bearer: &str,
    _ctx: &RequestContext,
    input: BindInput,
) -> Result<BoundOutput, McpError> {
    let binding = binding_of(&input)?;
    if let Some(refusal) = t.policy.refusal(&binding.server, &binding.tool) {
        return Err(fault(refusal));
    }
    let result = source_call(
        t,
        bearer,
        &binding.server,
        &binding.tool,
        binding.input.clone(),
    )
    .await?;
    let projected = project_binding(&data_owned(&result), &binding);
    if !projected.missing.is_empty() {
        return Err(fault(missing_text(&binding.tool, &projected.missing)));
    }
    let body = projected.body.ok_or_else(|| {
        fault(format!(
            "the result of {} projects to nothing",
            binding.tool
        ))
    })?;
    let shown = preview(&body);
    let now = chrono::Utc::now().to_rfc3339();
    let written = drive::rewrite(t, bearer, &input.document_id, |kept| {
        kept.binding = Some(binding.clone());
        kept.body = body.clone();
        kept.refreshed_at = Some(now.clone());
        kept.undeclared = true;
    })
    .await?;
    Ok(BoundOutput {
        document_id: input.document_id,
        revision_id: written.revision,
        preview: shown,
        needs_confirm: confirm_of(&written.kept),
        proposed: written.proposed,
    })
}
