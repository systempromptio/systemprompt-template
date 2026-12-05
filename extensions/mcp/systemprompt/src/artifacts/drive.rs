//! The person's Drive over HTTP: folders, an HTML document's create, read
//! and rewrite, each with the caller's bearer so core attributes it to the
//! agent acting for them.
//!
//! A rewrite names its base revision in `If-Match`; a base that is no longer
//! the head is read again and the change applied once more. A folder whose
//! agent cap is "suggest" answers a rewrite as a proposal, reported as such.

use reqwest::{Response, StatusCode};
use rmcp::ErrorData as McpError;
use serde_json::{Value, json};
use systemprompt_artifact_wire::{KeptArtifact, decode_html, page};

use super::ArtifactsToolset;

const MESSAGE: &str = "Kept from a conversation";
const HTML: &str = "text/html";

pub(super) enum PutAnswer {
    Committed(String),
    Proposed(String),
    Stale,
}

pub(super) struct Created {
    pub(super) document: String,
    pub(super) revision: String,
    pub(super) proposed: bool,
}

pub(super) struct Rewritten {
    pub(super) kept: KeptArtifact,
    pub(super) revision: String,
    pub(super) proposed: bool,
}

pub(super) fn fault(text: impl Into<String>) -> McpError {
    McpError::internal_error(text.into(), None)
}

pub(super) fn unfit(what: &str, error: &impl std::fmt::Display) -> McpError {
    McpError::invalid_params(format!("{what} does not fit: {error}"), None)
}

pub(super) fn fault_from(what: &str, error: &impl std::fmt::Display) -> McpError {
    fault(format!("{what}: {error}"))
}

fn offline(error: &reqwest::Error) -> McpError {
    fault(format!("the documents API could not be reached: {error}"))
}

async fn refused(what: &str, response: Response) -> McpError {
    let status = response.status().as_u16();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    let key = body.get("error_key").and_then(Value::as_str).unwrap_or("");
    let message = body.get("message").and_then(Value::as_str).unwrap_or("");
    fault(format!("{what} was refused ({status} {key}): {message}"))
}

pub(super) fn id_ok(id: &str) -> Result<&str, McpError> {
    if !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Ok(id);
    }
    Err(McpError::invalid_params(
        format!("{id:?} is not a document id"),
        None,
    ))
}

fn text_at<'a>(value: &'a Value, pointer: &str) -> Option<&'a str> {
    value.pointer(pointer).and_then(Value::as_str)
}

async fn find_folder(
    t: &ArtifactsToolset,
    bearer: &str,
    parent: Option<&str>,
    name: &str,
) -> Result<Option<String>, McpError> {
    let mut query = vec![("scope", "folder"), ("limit", "200")];
    if let Some(parent) = parent {
        query.push(("folder", parent));
    }
    let response = t
        .http
        .get(format!("{}/api/v1/document-folders", t.api))
        .bearer_auth(bearer)
        .query(&query)
        .send()
        .await
        .map_err(|e| offline(&e))?;
    if !response.status().is_success() {
        return Err(refused("listing folders", response).await);
    }
    let listing: Value = response.json().await.map_err(|e| offline(&e))?;
    Ok(listing
        .get("folders")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|f| f.get("name").and_then(Value::as_str) == Some(name))
        .filter(|f| f.get("parent_id").and_then(Value::as_str) == parent)
        .find_map(|f| f.get("id").and_then(Value::as_str).map(str::to_owned)))
}

pub(super) async fn folder_path(
    t: &ArtifactsToolset,
    bearer: &str,
    names: &[&str],
) -> Result<String, McpError> {
    let mut parent: Option<String> = None;
    for name in names {
        let found = find_folder(t, bearer, parent.as_deref(), name).await?;
        let id = if let Some(id) = found {
            id
        } else {
            let response = t
                .http
                .post(format!("{}/api/v1/document-folders", t.api))
                .bearer_auth(bearer)
                .json(&json!({"name": name, "parent_id": parent}))
                .send()
                .await
                .map_err(|e| offline(&e))?;
            if !response.status().is_success() {
                return Err(refused("creating a folder", response).await);
            }
            let folder: Value = response.json().await.map_err(|e| offline(&e))?;
            text_at(&folder, "/id")
                .map(str::to_owned)
                .ok_or_else(|| fault("the new folder has no id"))?
        };
        parent = Some(id);
    }
    parent.ok_or_else(|| fault("no folder was named"))
}

fn multipart(boundary: &str, name: &str, folder: &str, html: &str) -> Vec<u8> {
    let mut out = String::new();
    for (part, value) in [("name", name), ("folder_id", folder), ("message", MESSAGE)] {
        out.push_str(&format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{part}\"\r\n\r\n{value}\r\n"
        ));
    }
    out.push_str(&format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\n\
         Content-Type: {HTML}\r\n\r\n{html}\r\n--{boundary}--\r\n"
    ));
    out.into_bytes()
}

fn boundary_for(html: &str) -> String {
    let mut n = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
    loop {
        let boundary = format!("sp-artifact-{n:x}");
        if !html.contains(&boundary) {
            return boundary;
        }
        n = n.wrapping_add(1);
    }
}

pub(super) async fn create_html(
    t: &ArtifactsToolset,
    bearer: &str,
    (name, folder): (&str, &str),
    html: &str,
    context: Option<&str>,
) -> Result<Created, McpError> {
    let boundary = boundary_for(html);
    let mut request = t
        .http
        .post(format!("{}/api/v1/documents", t.api))
        .bearer_auth(bearer)
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(multipart(&boundary, name, folder, html));
    if let Some(context) = context {
        request = request.header("x-context-id", context);
    }
    let response = request.send().await.map_err(|e| offline(&e))?;
    if !response.status().is_success() {
        return Err(refused("creating the document", response).await);
    }
    let body: Value = response.json().await.map_err(|e| offline(&e))?;
    let document = text_at(&body, "/document/id")
        .or_else(|| text_at(&body, "/proposal/document_id"))
        .ok_or_else(|| fault("the new document has no id"))?;
    let revision = text_at(&body, "/revision/id").unwrap_or_default();
    Ok(Created {
        document: document.to_owned(),
        revision: revision.to_owned(),
        proposed: body.get("proposal").is_some(),
    })
}

pub(super) async fn read_html(
    t: &ArtifactsToolset,
    bearer: &str,
    id: &str,
) -> Result<(String, String), McpError> {
    let response = t
        .http
        .get(format!("{}/api/v1/documents/{}/content", t.api, id_ok(id)?))
        .bearer_auth(bearer)
        .send()
        .await
        .map_err(|e| offline(&e))?;
    if !response.status().is_success() {
        return Err(refused("reading the document", response).await);
    }
    let revision = response
        .headers()
        .get("etag")
        .and_then(|v| v.to_str().ok())
        .map(|tag| tag.trim_start_matches("W/").trim_matches('"').to_owned())
        .ok_or_else(|| fault("the document answered with no revision"))?;
    let html = response.text().await.map_err(|e| offline(&e))?;
    Ok((html, revision))
}

pub(super) async fn put_html(
    t: &ArtifactsToolset,
    bearer: &str,
    (id, base): (&str, &str),
    html: &str,
) -> Result<PutAnswer, McpError> {
    let response = t
        .http
        .put(format!("{}/api/v1/documents/{}/content", t.api, id_ok(id)?))
        .bearer_auth(bearer)
        .query(&[("message", MESSAGE)])
        .header("if-match", format!("\"{base}\""))
        .header("content-type", HTML)
        .body(html.to_owned())
        .send()
        .await
        .map_err(|e| offline(&e))?;
    match response.status() {
        StatusCode::CONFLICT => Ok(PutAnswer::Stale),
        status if status.is_success() => {
            let body: Value = response.json().await.map_err(|e| offline(&e))?;
            if let Some(proposal) = text_at(&body, "/proposal/id") {
                return Ok(PutAnswer::Proposed(proposal.to_owned()));
            }
            text_at(&body, "/revision/id")
                .map(|r| PutAnswer::Committed(r.to_owned()))
                .ok_or_else(|| fault("the write answered with no revision"))
        },
        _ => Err(refused("writing the document", response).await),
    }
}

pub(super) async fn rewrite(
    t: &ArtifactsToolset,
    bearer: &str,
    id: &str,
    change: impl Fn(&mut KeptArtifact),
) -> Result<Rewritten, McpError> {
    for _ in 0..2 {
        let (html, base) = read_html(t, bearer, id).await?;
        let mut kept =
            decode_html(&html).map_err(|e| fault(format!("{id} is not a kept artifact: {e}")))?;
        change(&mut kept);
        let page = page(&kept).map_err(|e| McpError::invalid_params(e.to_string(), None))?;
        match put_html(t, bearer, (id, &base), &page).await? {
            PutAnswer::Committed(revision) => {
                return Ok(Rewritten {
                    kept,
                    revision,
                    proposed: false,
                });
            },
            PutAnswer::Proposed(proposal) => {
                return Ok(Rewritten {
                    kept,
                    revision: proposal,
                    proposed: true,
                });
            },
            PutAnswer::Stale => {},
        }
    }
    Err(fault(
        "stale_base: the document kept changing while it was written; call again",
    ))
}
