//! Changing a kept artifact the agent did not just make. Core refuses an
//! agent replacing a document's content (403 `agent_forbidden`), so the
//! change is never written over the person's document from here. Core does
//! let an agent propose a whole new body with comment access (the documents
//! toolset's `documents_edit` with `content_blob_ref` and `mode: propose`,
//! after `documents_upload`), and the person accepts or rejects that
//! proposal in their own session. Both calls go through the instance's MCP
//! proxy, so governance holds them for the person as it would any agent's
//! document write. A newer proposal of the agent's supersedes its open one,
//! and a proposed revision cannot be read back (it is off the head chain), so
//! while one is open a further change is refused with its id rather than
//! dropping it. When the proposal is refused or held past its wait, the
//! change is kept as a new document beside the old one, which supersedes it,
//! and the answer says so. Nothing here writes as the person or calls the
//! live-page routes.

use rmcp::ErrorData as McpError;
use serde_json::{Value, json};
use systemprompt::models::RequestContext;
use systemprompt_artifact_wire::{KeptArtifact, data_owned, decode_html, page};

use super::drive::{self, fault};
use super::keep::clean;
use super::source::source_call;
use super::{ArtifactFault, ArtifactsToolset, context_of};

const MESSAGE: &str = "Proposed from a conversation";
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub(super) struct Revised {
    pub(super) kept: KeptArtifact,
    pub(super) document: String,
    pub(super) revision: String,
    pub(super) proposal: Option<String>,
    pub(super) note: Option<String>,
}

#[must_use]
pub(super) fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0usize, |acc, (i, b)| {
            acc | (usize::from(*b) << (16 - 8 * i))
        });
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * i)) & 63]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

// JSON: the documents API answers are read by pointer, one field each
fn text_at(value: &Value, pointer: &str) -> Option<String> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .map(str::to_owned)
}

async fn propose_body(
    t: &ArtifactsToolset,
    bearer: &str,
    (id, base, name): (&str, &str, &str),
    html: &str,
) -> Result<(String, String), McpError> {
    let server = t.server.as_str();
    let upload = source_call(
        t,
        bearer,
        server,
        "documents_upload",
        json!({"name": name, "mime": "text/html", "content_base64": base64(html.as_bytes())}),
    )
    .await?;
    let blob = text_at(&data_owned(&upload), "/blob_ref")
        .ok_or_else(|| fault("documents_upload answered with no blob_ref"))?;
    let edit = source_call(
        t,
        bearer,
        server,
        "documents_edit",
        json!({"document_id": id, "content_blob_ref": blob, "base_revision": base,
            "mode": "propose", "message": MESSAGE}),
    )
    .await?;
    let data = data_owned(&edit);
    let proposal = text_at(&data, "/proposal_id")
        .ok_or_else(|| fault("documents_edit answered with no proposal_id"))?;
    let revision = text_at(&data, "/revision_id")
        .ok_or_else(|| fault("documents_edit answered with no revision_id"))?;
    Ok((proposal, revision))
}

// Why: the agent's open proposal, which core would supersede with the next.
async fn open_proposed(t: &ArtifactsToolset, bearer: &str, id: &str) -> Option<String> {
    let response = t
        .http
        .get(format!(
            "{}/api/v1/documents/{}/proposals",
            t.api,
            drive::id_ok(id).ok()?
        ))
        .bearer_auth(bearer)
        .query(&[("status", "open")])
        .send()
        .await
        .ok()?;
    let body: Value = response.json().await.ok()?;
    body.get("proposals")?
        .as_array()?
        .iter()
        .filter(|p| p.get("actor_kind").and_then(Value::as_str) == Some("agent"))
        .filter(|p| p.get("status").and_then(Value::as_str) == Some("open"))
        .max_by_key(|p| {
            p.get("created_at")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .and_then(|p| text_at(p, "/id"))
}

async fn folder_of(t: &ArtifactsToolset, bearer: &str, id: &str) -> Result<String, McpError> {
    let response = t
        .http
        .get(format!("{}/api/v1/documents/{}", t.api, drive::id_ok(id)?))
        .bearer_auth(bearer)
        .send()
        .await
        .map_err(|e| drive::http_failed("the documents API could not be reached", e))?;
    let body: Value = response
        .json()
        .await
        .map_err(|e| drive::http_failed("the document could not be read", e))?;
    text_at(&body, "/document/folder_id")
        .or_else(|| text_at(&body, "/folder_id"))
        .ok_or_else(|| fault(format!("{id} is in no folder to keep beside")))
}

pub(super) async fn revise(
    t: &ArtifactsToolset,
    bearer: &str,
    ctx: &RequestContext,
    id: &str,
    change: impl Fn(&mut KeptArtifact),
) -> Result<Revised, McpError> {
    if let Some(open) = open_proposed(t, bearer, id).await {
        return Err(fault(format!(
            "proposal {open} on {id} is still open and a new one would replace it. Ask the \
             person to accept or reject it in their Drive first, then call again; for a new \
             artifact, pass binding and actions together to artifact_keep."
        )));
    }
    let (html, base) = drive::read_html(t, bearer, id).await?;
    let mut kept = decode_html(&html).map_err(|source| ArtifactFault::NotKept {
        id: id.to_owned(),
        source,
    })?;
    change(&mut kept);
    let page = page(&kept).map_err(ArtifactFault::Page)?;
    let name = format!("{}.html", clean(&kept.title, "Artifact"));
    match propose_body(t, bearer, (id, &base, &name), &page).await {
        Ok((proposal, revision)) => Ok(Revised {
            kept,
            document: id.to_owned(),
            revision,
            note: Some(format!(
                "Written as proposal {proposal} on {id}: the person accepts or rejects it in \
                 their Drive, then confirms the connector the first time they open it."
            )),
            proposal: Some(proposal),
        }),
        Err(refused) => {
            let folder = folder_of(t, bearer, id).await?;
            let context = context_of(ctx);
            let created =
                drive::create_html(t, bearer, (&name, &folder), &page, context.as_deref()).await?;
            Ok(Revised {
                kept,
                note: Some(format!(
                    "Superseded: a proposal on {id} was not accepted by the instance ({}). \
                     This change was kept as a new document {} beside it, which supersedes \
                     it; {id} is unchanged. Tell the person.",
                    refused.message, created.document
                )),
                document: created.document,
                revision: created.revision,
                proposal: None,
            })
        },
    }
}
