//! The live-page routes over HTTP: the manifest read and declared, the
//! viewer's consent, and one approved call. Each carries the desktop
//! account's bridge session, because a person's `ui` session lacks the `mcp`
//! audience the broker's forward needs and is answered 503, and each carries
//! the chat's owned context as `x-context-id`, without which core refuses the
//! forward. The person's own content write and the chat's context are in
//! [`super::broker_content`]. [`Wire`](super::wire::Wire) joins the broker to
//! the person's Drive client as the window's
//! [`KeptSeam`](super::seam::KeptSeam).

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
pub(crate) const CONTEXT_HEADER: &str = "x-context-id";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    Code(LivePageCode),
    Offline,
    Failed,
    // Why: this host has no signed-in person, or no Drive.
    Withheld,
    // Why: the call went through and the tool answered isError.
    ToolError,
    // Why: the chat has no owned context and none could be made.
    NoContext,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PutFault {
    Stale(Option<String>),
    Refused(Refusal),
}

#[derive(Debug, Clone)]
pub(crate) struct Broker {
    pub api: Url,
    // Why: the desktop account's bridge session (audience bridge and mcp):
    // the live-page routes and the chat's context.
    pub bridge_bearer: String,
    // Why: the person's ui session: a content write lands as theirs, since
    // core refuses an agent replacing content.
    pub person_bearer: Option<String>,
    pub http: reqwest::Client,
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

// Why: the auth middleware answers 401 with {code, message}, not the
// refusal shape; any 401 means the person signs in again.
pub(crate) fn refusal_of(status: u16, bytes: &[u8]) -> Refusal {
    if status == 401 {
        return Refusal::Code(LivePageCode::Reauth);
    }
    serde_json::from_slice::<LivePageRefusalBody>(bytes)
        .map_or(Refusal::Failed, |body| Refusal::Code(body.error_key))
}

impl Broker {
    fn live(&self, document: &str, tail: &str) -> Result<Url, Refusal> {
        self.api
            .join(&format!("{LIVE}{document}/{tail}"))
            .map_err(|_bad| Refusal::Failed)
    }

    pub(crate) async fn answer<T: DeserializeOwned>(
        request: reqwest::RequestBuilder,
    ) -> Result<T, Refusal> {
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
            return Err(refusal_of(status.as_u16(), &bytes));
        }
        serde_json::from_slice(&bytes).map_err(|_undecodable| Refusal::Failed)
    }

    async fn send<B: Serialize + Sync, T: DeserializeOwned>(
        &self,
        (method, url): (reqwest::Method, Url),
        body: Option<&B>,
        context: Option<&str>,
    ) -> Result<T, Refusal> {
        let context = context.ok_or(Refusal::NoContext)?;
        let mut request = self
            .http
            .request(method, url)
            .bearer_auth(&self.bridge_bearer)
            .header(CONTEXT_HEADER, context);
        if let Some(body) = body {
            let bytes = serde_json::to_vec(body).map_err(|_unwritable| Refusal::Failed)?;
            request = request
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(bytes);
        }
        Self::answer(request).await
    }

    pub(crate) async fn manifest(
        &self,
        document: &str,
        context: Option<&str>,
    ) -> Result<LivePageManifestView, Refusal> {
        let url = self.live(document, "manifest")?;
        self.send::<(), _>((reqwest::Method::GET, url), None, context)
            .await
    }

    pub(crate) async fn declare(
        &self,
        document: &str,
        capabilities: &Capabilities,
        context: Option<&str>,
    ) -> Result<LivePageManifestView, Refusal> {
        let url = self.live(document, "manifest")?;
        self.send((reqwest::Method::PUT, url), Some(capabilities), context)
            .await
    }

    pub(crate) async fn permissions(
        &self,
        document: &str,
        context: Option<&str>,
    ) -> Result<LivePagePermissions, Refusal> {
        let url = self.live(document, "permissions")?;
        self.send::<(), _>((reqwest::Method::GET, url), None, context)
            .await
    }

    pub(crate) async fn decide(
        &self,
        document: &str,
        (server, allow): (&str, bool),
        context: Option<&str>,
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
        self.send((reqwest::Method::POST, url), Some(&decide), context)
            .await
    }

    // Why: no approval travels, so only an operator's pinned read answers;
    // anything else is approval_required, which spends nothing.
    // JSON: an MCP tool's input and result are free-form JSON.
    pub(crate) async fn call(
        &self,
        document: &str,
        (server, tool, input): (&str, &str, Value),
        context: Option<&str>,
    ) -> Result<Value, Refusal> {
        let call = CallRequest {
            server: McpServerId::try_new(server.to_owned()).map_err(|_bad| Refusal::Failed)?,
            tool: McpToolName::try_new(tool.to_owned()).map_err(|_bad| Refusal::Failed)?,
            input: Some(input),
            approval: None,
            cache: Some(CacheOption::Switch(false)),
        };
        let result: Value = self
            .send(
                (reqwest::Method::POST, self.live(document, "mcp/call")?),
                Some(&call),
                context,
            )
            .await?;
        checked(result)
    }

    // Why: a write, or a read the operator has not pinned, is approved and
    // spent in one step; the result is never served from the cache.
    // JSON: an MCP tool's input and result are free-form JSON.
    pub(crate) async fn approve_and_call(
        &self,
        document: &str,
        (server, tool, input): (&str, &str, Value),
        context: Option<&str>,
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
                (reqwest::Method::POST, self.live(document, "mcp/approve")?),
                Some(&approve),
                context,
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
                (reqwest::Method::POST, self.live(document, "mcp/call")?),
                Some(&call),
                context,
            )
            .await?;
        checked(result)
    }
}
