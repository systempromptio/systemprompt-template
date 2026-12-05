//! `artifact_keep`: write a body as a new HTML document holding the kept
//! artifact's island, under `Artifacts/<project>/<conversation>`.

use rmcp::ErrorData as McpError;
use systemprompt::models::RequestContext;
use systemprompt_artifact_wire::{Body, KeptArtifact, Provenance, page, validate};

use super::drive::{self, fault};
use super::tools::{KeepInput, KeptOutput};
use super::{ArtifactsToolset, context_of};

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
        serde_json::from_value(input.body.clone()).map_err(|e| drive::unfit("the body", &e))?;
    let mut kept = KeptArtifact::new(title, body);
    kept.provenance = input.source.as_ref().map(|source| Provenance {
        session_id: context.unwrap_or_default().to_owned(),
        artifact_id: source.artifact.clone(),
        version: source.version,
    });
    validate(&kept).map_err(|e| McpError::invalid_params(e.to_string(), None))?;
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
    let kept = kept_of(&input, context.as_deref())?;
    let html = page(&kept).map_err(|e| fault(e.to_string()))?;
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
    })
}
