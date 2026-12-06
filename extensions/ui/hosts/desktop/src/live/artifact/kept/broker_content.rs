//! The two writes beside the live-page routes: the person's raw HTML content
//! write, which the Drive client has no verb for, with the person's `ui`
//! session (core refuses an agent replacing content, 403 `agent_forbidden`,
//! so the bridge session cannot write it), and the chat's instance context,
//! made with the bridge session (core answers a `ui` session 401 there).
//!
//! A write names its base in `If-Match`; one that is not the head is 409
//! `stale_base` with the head under `detail.head_revision`, which the caller
//! writes over once more without reading again.

// JSON: core's error bodies are read by pointer, not by a typed shape.
use serde_json::{Value, json};

use super::broker::{Broker, CONTEXT_HEADER, PutFault, Refusal, refusal_of};

const DOCUMENTS: &str = "api/v1/documents/";
const CONTEXTS: &str = "api/v1/core/contexts";

#[derive(serde::Deserialize)]
struct Committed {
    revision: CommittedRevision,
}

#[derive(serde::Deserialize)]
struct CommittedRevision {
    id: String,
}

#[must_use]
pub(crate) fn stale_head(bytes: &[u8]) -> Option<String> {
    serde_json::from_slice::<Value>(bytes)
        .ok()?
        .pointer("/detail/head_revision")?
        .as_str()
        .map(str::to_owned)
}

#[must_use]
pub(crate) fn context_of(bytes: &[u8]) -> Option<String> {
    let body = serde_json::from_slice::<Value>(bytes).ok()?;
    body.pointer("/data/context_id")
        .or_else(|| body.pointer("/context_id"))?
        .as_str()
        .map(str::to_owned)
}

impl Broker {
    pub(crate) async fn put_content(
        &self,
        document: &str,
        base: &str,
        html: &str,
        context: Option<&str>,
    ) -> Result<String, PutFault> {
        let person = self
            .person_bearer
            .as_deref()
            .ok_or(PutFault::Refused(Refusal::Code(
                systemprompt_models::documents::live_pages::LivePageCode::Reauth,
            )))?;
        let url = self
            .api
            .join(&format!("{DOCUMENTS}{document}/content"))
            .map_err(|_bad| PutFault::Refused(Refusal::Failed))?;
        let mut request = self
            .http
            .put(url)
            .bearer_auth(person)
            .header(reqwest::header::IF_MATCH, format!("\"{base}\""))
            .header(reqwest::header::CONTENT_TYPE, "text/html")
            .body(html.to_owned());
        if let Some(context) = context {
            request = request.header(CONTEXT_HEADER, context);
        }
        let response = request.send().await.map_err(|error| {
            tracing::warn!(%error, "content write went unanswered");
            PutFault::Refused(Refusal::Offline)
        })?;
        let status = response.status().as_u16();
        let bytes = response.bytes().await.map_err(|error| {
            tracing::warn!(%error, "content write answer was cut off");
            PutFault::Refused(Refusal::Offline)
        })?;
        match status {
            200 | 201 => serde_json::from_slice::<Committed>(&bytes)
                .map(|c| c.revision.id)
                .map_err(|_undecodable| PutFault::Refused(Refusal::Failed)),
            409 => Err(PutFault::Stale(stale_head(&bytes))),
            other => Err(PutFault::Refused(refusal_of(other, &bytes))),
        }
    }

    pub(crate) async fn create_context(&self, name: &str) -> Result<String, Refusal> {
        let url = self.api.join(CONTEXTS).map_err(|_bad| Refusal::Failed)?;
        let response = self
            .http
            .post(url)
            .bearer_auth(&self.bridge_bearer)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(json!({ "name": name }).to_string())
            .send()
            .await
            .map_err(|error| {
                tracing::warn!(%error, "instance context request went unanswered");
                Refusal::Offline
            })?;
        let status = response.status().as_u16();
        let bytes = response.bytes().await.map_err(|error| {
            tracing::warn!(%error, "instance context answer was cut off");
            Refusal::Offline
        })?;
        if status == 401 {
            return Err(refusal_of(status, &bytes));
        }
        if !(200..300).contains(&status) {
            return Err(Refusal::NoContext);
        }
        context_of(&bytes).ok_or(Refusal::NoContext)
    }
}
