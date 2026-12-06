//! The raw HTML content write the documents surface has no verb for: the
//! whole page replaced against a base revision, a stale base refused.

use super::broker::LiveBroker;
use super::refusal::PutFault;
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
            .ok_or(PutFault::Other)?;
        let mut request = self
            .http
            .put(url)
            .bearer_auth(self.access.token().as_str())
            .header(reqwest::header::IF_MATCH, format!("\"{base_revision}\""))
            .header(reqwest::header::CONTENT_TYPE, "text/html")
            .body(html);
        if let Some(context) = context {
            request = request.header("x-context-id", context);
        }
        let response = request.send().await.map_err(|_unreached| PutFault::Other)?;
        let status = response.status().as_u16();
        let bytes = response.bytes().await.map_err(|_cut| PutFault::Other)?;
        routes::committed(status, &bytes)
    }
}
