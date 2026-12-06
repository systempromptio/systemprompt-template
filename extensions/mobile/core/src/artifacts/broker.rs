//! [`LiveBroker`]: the live-page routes over HTTP with the signed-in
//! session's bearer: the manifest read and declared, the viewer's consent, a
//! call with no approval (an operator's pinned read) and one approved call. The
//! phone's session is the bridge session its sign-in minted (audiences `bridge`
//! and `mcp`), which the routes accept; every call names the conversation's
//! owned context as `x-context-id` and none is sent without one. Built again
//! for every job, so an ended session's access is refused rather than reused.

use serde_json::Value;
use systemprompt_mobile::{App, InstanceAccess, MobileError};
use url::Url;

use super::refusal::LiveFault;
use super::routes;

#[derive(Debug, Clone)]
pub struct LiveBroker {
    pub(super) access: InstanceAccess,
    pub(super) http: reqwest::Client,
}

impl LiveBroker {
    pub fn signed_in(app: &App) -> Result<Self, LiveFault> {
        match app.instance_access() {
            Ok(access) => Ok(Self {
                access,
                http: reqwest::Client::new(),
            }),
            Err(MobileError::NotSignedIn) => Err(LiveFault::NotSignedIn),
            Err(_other) => Err(LiveFault::Failed),
        }
    }

    pub(super) fn url(&self, path: Option<String>) -> Option<Url> {
        path.and_then(|path| self.access.url(&path).ok())
    }

    fn live(&self, document: &str, tail: &str) -> Result<Url, LiveFault> {
        self.url(routes::live_path(document, tail))
            .ok_or(LiveFault::Failed)
    }

    // JSON: the live-page routes carry MCP tool inputs and results, schema-less.
    async fn send(
        &self,
        method: reqwest::Method,
        url: Url,
        body: Option<&Value>,
        context: Option<&str>,
    ) -> Result<Value, LiveFault> {
        let (name, context) = routes::context_header(context)?;
        let mut request = self
            .http
            .request(method, url)
            .bearer_auth(self.access.token().as_str())
            .header(name, context);
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request.send().await.map_err(|error| {
            tracing::warn!(%error, "live-page request went unanswered");
            LiveFault::Offline
        })?;
        let status = response.status().as_u16();
        let bytes = response.bytes().await.map_err(|error| {
            tracing::warn!(%error, "live-page answer was cut off");
            LiveFault::Offline
        })?;
        routes::answer(status, &bytes)
    }

    // JSON: the live-page routes carry MCP tool inputs and results, schema-less.
    pub async fn manifest(
        &self,
        document: &str,
        context: Option<&str>,
    ) -> Result<Value, LiveFault> {
        let url = self.live(document, "manifest")?;
        self.send(reqwest::Method::GET, url, None, context).await
    }

    // JSON: the live-page routes carry MCP tool inputs and results, schema-less.
    pub async fn declare(
        &self,
        document: &str,
        capabilities: Value,
        context: Option<&str>,
    ) -> Result<Value, LiveFault> {
        let url = self.live(document, "manifest")?;
        self.send(reqwest::Method::PUT, url, Some(&capabilities), context)
            .await
    }

    // JSON: the live-page routes carry MCP tool inputs and results, schema-less.
    pub async fn permissions(
        &self,
        document: &str,
        context: Option<&str>,
    ) -> Result<Value, LiveFault> {
        let url = self.live(document, "permissions")?;
        self.send(reqwest::Method::GET, url, None, context).await
    }

    // JSON: the live-page routes carry MCP tool inputs and results, schema-less.
    pub async fn decide(
        &self,
        document: &str,
        (server, allow): (&str, bool),
        context: Option<&str>,
    ) -> Result<Value, LiveFault> {
        let url = self.live(document, "permissions")?;
        let body = routes::decide_body(server, allow);
        self.send(reqwest::Method::POST, url, Some(&body), context)
            .await
    }

    // Why: no approval travels, so core answers approval_required to
    // anything but an operator's pinned read, and nothing is spent.
    // JSON: the live-page routes carry MCP tool inputs and results, schema-less.
    pub async fn call(
        &self,
        document: &str,
        (server, tool, input): (&str, &str, Value),
        context: Option<&str>,
    ) -> Result<Value, LiveFault> {
        let body = routes::read_body(server, tool, &input);
        let result = self
            .send(
                reqwest::Method::POST,
                self.live(document, "mcp/call")?,
                Some(&body),
                context,
            )
            .await?;
        routes::checked(result)
    }

    // Why: the person pressed Refresh, so a call core will not serve as a
    // read is approved and spent as their act.
    // JSON: the live-page routes carry MCP tool inputs and results, schema-less.
    pub async fn read_or_approve(
        &self,
        document: &str,
        (server, tool, input): (&str, &str, Value),
        context: Option<&str>,
    ) -> Result<Value, LiveFault> {
        match self
            .call(document, (server, tool, input.clone()), context)
            .await
        {
            Err(fault) if routes::needs_approval(&fault) => {
                self.approve_and_call(document, (server, tool, input), context)
                    .await
            },
            done => done,
        }
    }

    // Why: a write, or a read the operator has not pinned, is approved and
    // spent in one step; the result is never served from the cache.
    // JSON: the live-page routes carry MCP tool inputs and results, schema-less.
    pub async fn approve_and_call(
        &self,
        document: &str,
        (server, tool, input): (&str, &str, Value),
        context: Option<&str>,
    ) -> Result<Value, LiveFault> {
        let approve = routes::approve_body(server, tool, &input);
        let grant = self
            .send(
                reqwest::Method::POST,
                self.live(document, "mcp/approve")?,
                Some(&approve),
                context,
            )
            .await?;
        let approval = grant.get("approval").cloned().ok_or(LiveFault::Failed)?;
        let call = routes::call_body(server, tool, &input, &approval);
        let result = self
            .send(
                reqwest::Method::POST,
                self.live(document, "mcp/call")?,
                Some(&call),
                context,
            )
            .await?;
        routes::checked(result)
    }
}
