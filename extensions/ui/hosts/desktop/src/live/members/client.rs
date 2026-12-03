//! The one HTTP path from this window to the business members' routes.
//!
//! Core's harness client has typed clients for its own members only (Drive,
//! Brain, notifications); the install members (page-editor, seo, crm,
//! crm-google, messaging) serve plain `/api/<member>` routes it does not
//! know. So this client follows the notifications client's rules by hand:
//! the account's bearer from its `CredentialSource` through `with_jwt`
//! (minted again once on a 401), the instance's own origin, no redirects
//! (the shared `HttpClient` refuses them), a bounded answer, and a
//! transport error reported without its URL.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use reqwest::Method;
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use serde::Serialize;
use serde::de::DeserializeOwned;
use systemprompt_device::client::{
    ClientError, CredentialSource, HttpClient, TransportFailure, with_jwt,
};
use systemprompt_device::protocol::Jwt;
use url::Url;

use super::error::{MembersError, from_answer};
use super::messages_sse::EventStream;

const TIMEOUT: Duration = Duration::from_secs(30);
const STREAM_TIMEOUT: Duration = Duration::from_secs(60 * 60);
const LIMIT: usize = 4 * 1024 * 1024;

/// One request: its method, its path on the instance and its query.
#[derive(Debug, Clone)]
pub struct Call {
    pub method: Method,
    pub path: String,
    pub query: Vec<(&'static str, String)>,
    pub endpoint: &'static str,
}

impl Call {
    #[must_use]
    pub fn get(endpoint: &'static str, path: impl Into<String>) -> Self {
        Self {
            method: Method::GET,
            path: path.into(),
            query: Vec::new(),
            endpoint,
        }
    }

    #[must_use]
    pub fn post(endpoint: &'static str, path: impl Into<String>) -> Self {
        Self {
            method: Method::POST,
            ..Self::get(endpoint, path)
        }
    }

    #[must_use]
    pub fn delete(endpoint: &'static str, path: impl Into<String>) -> Self {
        Self {
            method: Method::DELETE,
            ..Self::get(endpoint, path)
        }
    }

    #[must_use]
    pub fn put(endpoint: &'static str, path: impl Into<String>) -> Self {
        Self {
            method: Method::PUT,
            ..Self::get(endpoint, path)
        }
    }

    #[must_use]
    pub fn with(mut self, name: &'static str, value: impl Into<String>) -> Self {
        let value = value.into();
        if !value.is_empty() {
            self.query.push((name, value));
        }
        self
    }
}

struct Answer {
    status: u16,
    body: Vec<u8>,
}

/// The signed-in instance's business routes. Cheap to clone; the credential
/// stays with its `CredentialSource`.
#[derive(Clone)]
pub struct MembersClient {
    base: Url,
    http: HttpClient,
    credentials: Arc<dyn CredentialSource>,
}

impl fmt::Debug for MembersClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MembersClient")
            .field("base", &self.base.as_str())
            .finish_non_exhaustive()
    }
}

impl MembersClient {
    #[must_use]
    pub const fn new(base: Url, http: HttpClient, credentials: Arc<dyn CredentialSource>) -> Self {
        Self {
            base,
            http,
            credentials,
        }
    }

    // Why: a web page of the instance, for the steps a browser session
    // takes (approve, publish, send) and the page preview.
    #[must_use]
    pub fn page_url(&self, path: &str) -> Option<Url> {
        self.base.join(path).ok()
    }

    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        self.base == other.base && Arc::ptr_eq(&self.credentials, &other.credentials)
    }

    pub async fn stream(&self, call: Call) -> Result<EventStream, MembersError> {
        let url = self.url(&call)?;
        let endpoint = call.endpoint;
        let mut response = with_jwt(&*self.credentials, |jwt| {
            self.connect(endpoint, url.clone(), jwt)
        })
        .await?;
        let status = response.status().as_u16();
        if (200..300).contains(&status) {
            return Ok(EventStream::new(response));
        }
        let mut body = Vec::new();
        while let Ok(Some(chunk)) = response.chunk().await {
            if body.len().saturating_add(chunk.len()) > LIMIT {
                break;
            }
            body.extend_from_slice(&chunk);
        }
        Err(from_answer(status, &body))
    }

    async fn connect(
        &self,
        endpoint: &'static str,
        url: Url,
        jwt: Jwt,
    ) -> Result<reqwest::Response, ClientError> {
        let response = self
            .http
            .reqwest()
            .get(url)
            .bearer_auth(jwt.expose())
            .header(ACCEPT, "text/event-stream")
            .timeout(STREAM_TIMEOUT)
            .send()
            .await
            .map_err(|e| transport(endpoint, e))?;
        if response.status().as_u16() == 401 {
            return Err(ClientError::Unauthorized {
                endpoint,
                error_key: None,
            });
        }
        Ok(response)
    }

    fn url(&self, call: &Call) -> Result<Url, MembersError> {
        let mut url = self
            .base
            .join(&call.path)
            .map_err(|e| MembersError::Protocol(e.to_string()))?;
        if url.origin() != self.base.origin() {
            return Err(MembersError::Protocol(
                "the path left the instance".to_owned(),
            ));
        }
        if !call.query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (name, value) in &call.query {
                pairs.append_pair(name, value);
            }
        }
        Ok(url)
    }

    pub async fn get<T: DeserializeOwned>(&self, call: Call) -> Result<T, MembersError> {
        self.json(call, None::<&()>).await
    }

    pub async fn json<T: DeserializeOwned>(
        &self,
        call: Call,
        body: Option<&(impl Serialize + Sync)>,
    ) -> Result<T, MembersError> {
        let bytes = self.send(call, body).await?;
        serde_json::from_slice(&bytes).map_err(|e| MembersError::Protocol(e.to_string()))
    }

    pub async fn send(
        &self,
        call: Call,
        body: Option<&(impl Serialize + Sync)>,
    ) -> Result<Vec<u8>, MembersError> {
        let url = self.url(&call)?;
        let payload = body
            .map(serde_json::to_vec)
            .transpose()
            .map_err(|e| MembersError::Protocol(e.to_string()))?;
        let answer = with_jwt(&*self.credentials, |jwt| {
            self.once(&call, url.clone(), payload.clone(), jwt)
        })
        .await?;
        if (200..300).contains(&answer.status) {
            Ok(answer.body)
        } else {
            Err(from_answer(answer.status, &answer.body))
        }
    }

    async fn once(
        &self,
        call: &Call,
        url: Url,
        payload: Option<Vec<u8>>,
        jwt: Jwt,
    ) -> Result<Answer, ClientError> {
        let endpoint = call.endpoint;
        let mut request = self
            .http
            .reqwest()
            .request(call.method.clone(), url)
            .bearer_auth(jwt.expose())
            .header(ACCEPT, "application/json")
            .timeout(TIMEOUT);
        if let Some(payload) = payload {
            request = request
                .header(CONTENT_TYPE, "application/json")
                .body(payload);
        }
        let mut response = request.send().await.map_err(|e| transport(endpoint, e))?;
        let status = response.status().as_u16();
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|e| transport(endpoint, e))? {
            if body.len().saturating_add(chunk.len()) > LIMIT {
                return Err(ClientError::Protocol {
                    endpoint,
                    status: Some(status),
                    what: "the answer is larger than this route allows".to_owned(),
                    detail: None,
                });
            }
            body.extend_from_slice(&chunk);
        }
        if status == 401 {
            return Err(ClientError::Unauthorized {
                endpoint,
                error_key: None,
            });
        }
        Ok(Answer { status, body })
    }
}

fn transport(endpoint: &'static str, error: reqwest::Error) -> ClientError {
    ClientError::Unreachable {
        endpoint,
        cause: TransportFailure::Request(error.without_url()),
    }
}
