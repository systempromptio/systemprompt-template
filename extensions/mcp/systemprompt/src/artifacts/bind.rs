//! `artifact_bind`: check a proposed binding by running its tool once as
//! the person, then propose it on the kept artifact marked undeclared (see
//! [`super::revise`]); `artifact_keep` checks a binding given at creation
//! the same way.
//!
//! A path that names nothing writes nothing: the answer lists each such path
//! with the field names that do exist where the walk stopped. When the
//! result has no rows, the paths read inside each row cannot be checked, and
//! the answer says plainly that they are unverified.

use rmcp::ErrorData as McpError;
use systemprompt::models::RequestContext;
use systemprompt_artifact_wire::{
    Binding, Body, Freshness, KeptArtifact, Missing, Projection, capabilities, data_owned,
    project_binding,
};

use super::drive::{self, fault};
use super::source::source_call;
use super::tools::{BindInput, BindSpec, BoundOutput, CONFIRM_NOTE, Confirm};
use super::{ArtifactsToolset, revise};

pub(super) struct Checked {
    pub(super) binding: Binding,
    pub(super) body: Body,
    pub(super) preview: String,
    pub(super) unverified: Vec<String>,
}

pub(super) fn spec_of(input: &BindInput) -> BindSpec {
    BindSpec {
        server: input.server.clone(),
        tool: input.tool.clone(),
        input: input.input.clone(),
        projection: input.projection.clone(),
        freshness: input.freshness.clone(),
    }
}

pub(super) fn binding_of_spec(input: &BindSpec) -> Result<Binding, McpError> {
    let projection: Projection = serde_json::from_value(input.projection.clone())
        .map_err(|e| drive::unfit("the projection", e))?;
    let freshness: Freshness = match &input.freshness {
        Some(value) => {
            serde_json::from_value(value.clone()).map_err(|e| drive::unfit("freshness", e))?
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

#[must_use]
pub(super) fn unverified_text(unverified: &[String]) -> Option<String> {
    if unverified.is_empty() {
        return None;
    }
    Some(format!(
        "The tool returned no rows, so these paths were not checked and may be wrong: {}. \
         Confirm the field names, or bind again when there is data.",
        unverified.join(", ")
    ))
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

pub(super) async fn check(
    t: &ArtifactsToolset,
    bearer: &str,
    spec: &BindSpec,
) -> Result<Checked, McpError> {
    let binding = binding_of_spec(spec)?;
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
    Ok(Checked {
        preview: preview(&body),
        binding,
        body,
        unverified: projected.unverified,
    })
}

pub(super) async fn bind(
    t: &ArtifactsToolset,
    bearer: &str,
    ctx: &RequestContext,
    input: BindInput,
) -> Result<BoundOutput, McpError> {
    let checked = check(t, bearer, &spec_of(&input)).await?;
    let now = chrono::Utc::now().to_rfc3339();
    let revised = revise::revise(t, bearer, ctx, &input.document_id, |kept| {
        kept.binding = Some(checked.binding.clone());
        kept.body = checked.body.clone();
        kept.refreshed_at = Some(now.clone());
        kept.undeclared = true;
    })
    .await?;
    let note = [revised.note, unverified_text(&checked.unverified)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    Ok(BoundOutput {
        document_id: revised.document,
        revision_id: revised.revision,
        preview: checked.preview,
        needs_confirm: confirm_of(&revised.kept),
        proposed: revised.proposal.is_some(),
        proposal_id: revised.proposal,
        unverified: checked.unverified,
        note: Some(note).filter(|n| !n.is_empty()),
    })
}
