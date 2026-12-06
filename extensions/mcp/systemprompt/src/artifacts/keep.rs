//! `artifact_keep`: write a body as a new HTML document holding the kept
//! artifact's island, under Artifacts/<project>/<conversation>. A binding
//! and actions given here are checked as `artifact_bind` and
//! `artifact_propose_actions` check them and written undeclared in the same
//! create, the one write an agent may make; the person's session declares
//! them the first time they open it.

use rmcp::ErrorData as McpError;
use systemprompt::models::RequestContext;
use systemprompt_artifact_wire::{Body, KeptArtifact, Provenance, page, validate};

use super::actions::actions_of;
use super::bind::{check, confirm_of, unverified_text};
use super::drive::{self, fault};
use super::tools::{KeepInput, KeptOutput};
use super::{ArtifactFault, ArtifactsToolset, context_of};

const ROOT: &str = "Artifacts";
const PROJECT: &str = "Chats";
const NAME_MAX: usize = 80;

pub(super) fn clean(name: &str, fallback: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| match c {
            '/' | '\\' | '"' => '-',
            c if c.is_control() => ' ',
            c => c,
        })
        .take(NAME_MAX)
        .collect();
    let cleaned = cleaned.trim().to_owned();
    if cleaned.is_empty() {
        fallback.to_owned()
    } else {
        cleaned
    }
}

pub(super) fn kept_of(input: &KeepInput, context: Option<&str>) -> Result<KeptArtifact, McpError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(McpError::invalid_params("give the artifact a title", None));
    }
    let body: Body =
        serde_json::from_value(input.body.clone()).map_err(|e| drive::unfit("the body", e))?;
    let mut kept = KeptArtifact::new(title, body);
    kept.provenance = input.source.as_ref().map(|source| Provenance {
        session_id: context.unwrap_or_default().to_owned(),
        artifact_id: source.artifact.clone(),
        version: source.version,
    });
    validate(&kept).map_err(ArtifactFault::Invalid)?;
    Ok(kept)
}

pub(super) fn places(input: &KeepInput, context: Option<&str>) -> (String, String) {
    let short: String = context.unwrap_or("Chat").chars().take(8).collect();
    (
        clean(input.project.as_deref().unwrap_or(PROJECT), PROJECT),
        clean(input.conversation.as_deref().unwrap_or(&short), &short),
    )
}

pub(super) async fn keep(
    t: &ArtifactsToolset,
    bearer: &str,
    ctx: &RequestContext,
    input: KeepInput,
) -> Result<KeptOutput, McpError> {
    let context = context_of(ctx);
    let mut kept = kept_of(&input, context.as_deref())?;
    let actions = if input.actions.is_empty() {
        Vec::new()
    } else {
        actions_of(&input.actions, &t.policy)?
    };
    let checked = match &input.binding {
        Some(spec) => Some(check(t, bearer, spec).await?),
        None => None,
    };
    let mut preview = None;
    let mut unverified = Vec::new();
    if let Some(checked) = checked {
        kept.body = checked.body;
        kept.binding = Some(checked.binding);
        kept.refreshed_at = Some(chrono::Utc::now().to_rfc3339());
        preview = Some(checked.preview);
        unverified = checked.unverified;
    }
    kept.actions = actions;
    let live = kept.binding.is_some() || !kept.actions.is_empty();
    kept.undeclared = live;
    validate(&kept).map_err(ArtifactFault::Invalid)?;
    let html = page(&kept).map_err(ArtifactFault::Page)?;
    let (project, conversation) = places(&input, context.as_deref());
    let folder = drive::folder_path(t, bearer, &[ROOT, &project, &conversation]).await?;
    let name = format!("{}.html", clean(&kept.title, "Artifact"));
    let created =
        drive::create_html(t, bearer, (&name, &folder), &html, context.as_deref()).await?;
    Ok(KeptOutput {
        document_id: created.document,
        revision_id: created.revision,
        name,
        folder: format!("{ROOT}/{project}/{conversation}"),
        context,
        proposed: created.proposed,
        preview,
        note: unverified_text(&unverified),
        unverified,
        needs_confirm: live.then(|| confirm_of(&kept)),
    })
}
