//! The raw HTML content write the documents surface has no verb for: the
//! whole page replaced against a base revision. A stale base is refused with
//! the head under `detail.head_revision`; a write core takes for an agent's
//! is refused `agent_forbidden`, which the host words.

use super::broker::LiveBroker;
use super::refusal::{LiveFault, PutFault};
use super::routes;

impl LiveBroker {
    pub async fn put_html(
        &self,
        document: &str,
        base_revision: &str,
        html: String,
        context: Option<&str>,
    ) -> Result<String, PutFault> {
        let url = self
            .url(routes::content_path(document))
            .ok_or(PutFault::Refused(LiveFault::Failed))?;
        let mut request = self
            .http
            .put(url)
            .bearer_auth(self.access.token().as_str())
            .header(reqwest::header::IF_MATCH, format!("\"{base_revision}\""))
            .header(reqwest::header::CONTENT_TYPE, "text/html")
            .body(html);
        if let Some(context) = context {
            request = request.header(routes::CONTEXT_HEADER, context);
        }
        let response = request.send().await.map_err(|error| {
            tracing::warn!(%error, "content write went unanswered");
            PutFault::Refused(LiveFault::Offline)
        })?;
        let status = response.status().as_u16();
        let bytes = response.bytes().await.map_err(|error| {
            tracing::warn!(%error, "content write answer was cut off");
            PutFault::Refused(LiveFault::Offline)
        })?;
        routes::committed(status, &bytes)
    }
}
