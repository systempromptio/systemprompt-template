//! The person's live-page and content routes over HTTP, called with the
//! signed-in session's bearer: the manifest read and declared, the viewer's
//! consent, one approved call, and a raw HTML content write the Drive client
//! has no verb for. [`Wire`] joins it to the person's Drive client as the
//! window's [`KeptSeam`].

use serde::Serialize;
use serde::de::DeserializeOwned;
// JSON: MCP-protocol boundary, a tool's input and result are schema-less.
use serde_json::Value;
use systemprompt_identifiers::{McpServerId, McpToolName};
use systemprompt_models::documents::live_pages::{
    ApprovalGrant, ApproveRequest, CacheOption, CallRequest, Capabilities, ConsentDecision,
    DecideRequest, LivePageCode, LivePageManifestView, LivePagePermissions, LivePageRefusalBody,
};
use url::Url;

const LIVE: &str = "api/v1/documents/live-pages/";
const DOCUMENTS: &str = "api/v1/documents/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    Code(LivePageCode),
    Offline,
    Failed,
    // Why: this host has no signed-in person, or no Drive.
    Withheld,
    // Why: the call went through and the tool answered isError.
    ToolError,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PutFault {
    Stale(Option<String>),
    Other,
}

#[derive(Debug, Clone)]
pub(crate) struct Broker {
    pub api: Url,
    pub bearer: String,
    pub http: reqwest::Client,
}

#[derive(serde::Deserialize)]
struct Committed {
    revision: CommittedRevision,
}

#[derive(serde::Deserialize)]
struct CommittedRevision {
    id: String,
}

// Why: a tool that answered with an error went through the broker, yet its
// result is no data to project.
// JSON: an MCP tool's input and result are free-form JSON.
pub(crate) fn checked(result: Value) -> Result<Value, Refusal> {
    if result.get("isError").and_then(Value::as_bool) == Some(true) {
        return Err(Refusal::ToolError);
    }
    Ok(result)
}

impl Broker {
    fn live(&self, document: &str, tail: &str) -> Result<Url, Refusal> {
        self.api
            .join(&format!("{LIVE}{document}/{tail}"))
            .map_err(|_bad| Refusal::Failed)
    }

    async fn answer<T: DeserializeOwned>(request: reqwest::RequestBuilder) -> Result<T, Refusal> {
        let response = request.send().await.map_err(|error| {
            tracing::debug!(%error, "the live-page broker was not reached");
            Refusal::Offline
        })?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(|error| {
            tracing::debug!(%error, "the live-page broker's answer was cut off");
            Refusal::Offline
        })?;
        if status.is_client_error() || status.is_server_error() {
            return Err(serde_json::from_slice::<LivePageRefusalBody>(&bytes)
                .map_or(Refusal::Failed, |body| Refusal::Code(body.error_key)));
        }
        serde_json::from_slice(&bytes).map_err(|_undecodable| Refusal::Failed)
    }

    async fn send<B: Serialize + Sync, T: DeserializeOwned>(
        &self,
        method: reqwest::Method,
        url: Url,
        body: Option<&B>,
    ) -> Result<T, Refusal> {
        let mut request = self.http.request(method, url).bearer_auth(&self.bearer);
        if let Some(body) = body {
            let bytes = serde_json::to_vec(body).map_err(|_unwritable| Refusal::Failed)?;
            request = request
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(bytes);
        }
        Self::answer(request).await
    }

    pub(crate) async fn manifest(&self, document: &str) -> Result<LivePageManifestView, Refusal> {
        let url = self.live(document, "manifest")?;
        self.send::<(), _>(reqwest::Method::GET, url, None).await
    }

    pub(crate) async fn declare(
        &self,
        document: &str,
        capabilities: &Capabilities,
    ) -> Result<LivePageManifestView, Refusal> {
        let url = self.live(document, "manifest")?;
        self.send(reqwest::Method::PUT, url, Some(capabilities))
            .await
    }

    pub(crate) async fn permissions(&self, document: &str) -> Result<LivePagePermissions, Refusal> {
        let url = self.live(document, "permissions")?;
        self.send::<(), _>(reqwest::Method::GET, url, None).await
    }

    pub(crate) async fn decide(
        &self,
        document: &str,
        server: &str,
        allow: bool,
    ) -> Result<LivePagePermissions, Refusal> {
        let url = self.live(document, "permissions")?;
        let decide = DecideRequest {
            scope: format!("mcp:{server}"),
            decision: if allow {
                ConsentDecision::Granted
            } else {
                ConsentDecision::Denied
            },
        };
        self.send(reqwest::Method::POST, url, Some(&decide)).await
    }

    // Why: every tool counts as a write at the pin, so a call is approved
    // and spent in one step; the result is never served from the cache.
    // JSON: an MCP tool's input and result are free-form JSON.
    pub(crate) async fn approve_and_call(
        &self,
        document: &str,
        server: &str,
        tool: &str,
        input: Value,
    ) -> Result<Value, Refusal> {
        let server = McpServerId::try_new(server.to_owned()).map_err(|_bad| Refusal::Failed)?;
        let tool = McpToolName::try_new(tool.to_owned()).map_err(|_bad| Refusal::Failed)?;
        let approve = ApproveRequest {
            server: server.clone(),
            tool: tool.clone(),
            input: Some(input.clone()),
        };
        let grant: ApprovalGrant = self
            .send(
                reqwest::Method::POST,
                self.live(document, "mcp/approve")?,
                Some(&approve),
            )
            .await?;
        let call = CallRequest {
            server,
            tool,
            input: Some(input),
            approval: Some(grant.approval),
            cache: Some(CacheOption::Switch(false)),
        };
        let result: Value = self
            .send(
                reqwest::Method::POST,
                self.live(document, "mcp/call")?,
                Some(&call),
            )
            .await?;
        checked(result)
    }

    pub(crate) async fn put_content(
        &self,
        document: &str,
        base: &str,
        html: &str,
        context: Option<&str>,
    ) -> Result<String, PutFault> {
        let url = self
            .api
            .join(&format!("{DOCUMENTS}{document}/content"))
            .map_err(|_bad| PutFault::Other)?;
        let mut request = self
            .http
            .put(url)
            .bearer_auth(&self.bearer)
            .header(reqwest::header::IF_MATCH, format!("\"{base}\""))
            .header(reqwest::header::CONTENT_TYPE, "text/html")
            .body(html.to_owned());
        if let Some(context) = context {
            request = request.header("x-context-id", context);
        }
        let response = request.send().await.map_err(|error| {
            tracing::debug!(%error, "the kept page's write was not delivered");
            PutFault::Other
        })?;
        let status = response.status().as_u16();
        let bytes = response.bytes().await.map_err(|error| {
            tracing::debug!(%error, "the kept page's write answer was cut off");
            PutFault::Other
        })?;
        match status {
            200 | 201 => serde_json::from_slice::<Committed>(&bytes)
                .map(|c| c.revision.id)
                .map_err(|_undecodable| PutFault::Other),
            // Why: a base that is not the head; the caller reads the
            // head again rather than trusting a body whose shape is unproven.
            409 => Err(PutFault::Stale(None)),
            _ => Err(PutFault::Other),
        }
    }
}
