//! [`KnowledgeClient`]: the knowledge routes over HTTP.
//!
//! Every call goes to the account's own origin with its bearer token, which
//! never appears in an error or in `Debug`. A refusal is read from the
//! instance's error envelope: its status, `error_key` and message, and for a
//! moved variant the conflict in `details`.

use crate::exchange::KnowledgeRevisionConflict;
use futures_util::StreamExt;
use reqwest::{Client, Method, RequestBuilder, Response, header};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use systemprompt_identifiers::SessionToken;
use url::Url;

use super::error::SLUG_TAKEN;
use super::{
    KnowledgeClientError, KnowledgeClientResult, KnowledgeDownload, KnowledgeDownloadStream,
};
use crate::paths::{ADMIN_KNOWLEDGE_BASE, KNOWLEDGE_BASE};

const OCTET_STREAM: &str = "application/octet-stream";
const REVISION_CONFLICT: &str = "revision_conflict";

/// One account's knowledge client.
#[derive(Clone)]
pub struct KnowledgeClient {
    http: Client,
    base: Url,
    token: SessionToken,
}

impl std::fmt::Debug for KnowledgeClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KnowledgeClient")
            .field("base", &self.base.as_str())
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Deserialize)]
struct Envelope {
    #[serde(default)]
    message: String,
    #[serde(default)]
    error_key: Option<String>,
    #[serde(default)]
    details: Option<String>,
}

impl KnowledgeClient {
    pub fn new(base_url: &str, token: SessionToken, http: Client) -> KnowledgeClientResult<Self> {
        let base = Url::parse(base_url.trim_end_matches('/'))?;
        if base.cannot_be_a_base() {
            return Err(url::ParseError::RelativeUrlWithCannotBeABaseBase.into());
        }
        Ok(Self { http, base, token })
    }

    // Why: for a host with no HTTP client of its own to share.
    pub fn connect(base_url: &str, token: SessionToken) -> KnowledgeClientResult<Self> {
        Self::new(base_url, token, Client::new())
    }

    #[must_use]
    pub fn base_url(&self) -> &str {
        self.base.as_str()
    }

    pub(super) fn url(&self, route: &str, params: &[(&str, &str)]) -> Url {
        self.url_under(KNOWLEDGE_BASE, route, params)
    }

    pub(super) fn admin_url(&self, route: &str) -> Url {
        self.url_under(ADMIN_KNOWLEDGE_BASE, route, &[])
    }

    fn url_under(&self, base: &str, route: &str, params: &[(&str, &str)]) -> Url {
        let mut path = route.to_owned();
        for (name, value) in params {
            path = path.replace(&format!("{{{name}}}"), &segment(value));
        }
        let mut url = self.base.clone();
        let prefix = url.path().trim_end_matches('/').to_owned();
        url.set_path(&format!("{prefix}{base}{path}"));
        url
    }

    pub(super) fn request(&self, method: Method, url: Url) -> RequestBuilder {
        self.http
            .request(method, url)
            .bearer_auth(self.token.as_str())
    }

    pub(super) async fn call<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
    ) -> KnowledgeClientResult<T> {
        let response = accepted(request).await?;
        let bytes = response
            .bytes()
            .await
            .map_err(KnowledgeClientError::Transport)?;
        serde_json::from_slice(&bytes).map_err(KnowledgeClientError::Undecodable)
    }

    pub(super) async fn download(
        &self,
        request: RequestBuilder,
    ) -> KnowledgeClientResult<KnowledgeDownload> {
        let response = accepted(request).await?;
        let mimetype = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or(OCTET_STREAM)
            .to_owned();
        let bytes = response
            .bytes()
            .await
            .map_err(KnowledgeClientError::Transport)?;
        Ok(KnowledgeDownload {
            mimetype,
            bytes: bytes.to_vec(),
        })
    }

    pub(super) async fn download_stream(
        &self,
        request: RequestBuilder,
    ) -> KnowledgeClientResult<KnowledgeDownloadStream> {
        let response = accepted(request).await?;
        let mimetype = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or(OCTET_STREAM)
            .to_owned();
        let size = response.content_length();
        let body = response
            .bytes_stream()
            .map(|chunk| chunk.map_err(KnowledgeClientError::Transport));
        Ok(KnowledgeDownloadStream {
            mimetype,
            size,
            body: Box::pin(body),
        })
    }
}

async fn accepted(request: RequestBuilder) -> KnowledgeClientResult<Response> {
    let response = request
        .send()
        .await
        .map_err(KnowledgeClientError::Transport)?;
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let body = response
        .bytes()
        .await
        .map_err(KnowledgeClientError::Transport)?;
    Err(refusal(status.as_u16(), &body))
}

#[must_use]
pub fn refusal(status: u16, body: &[u8]) -> KnowledgeClientError {
    let Ok(envelope) = serde_json::from_slice::<Envelope>(body) else {
        return KnowledgeClientError::Refused {
            status,
            key: None,
            message: String::from_utf8_lossy(body).into_owned(),
        };
    };
    if envelope.error_key.as_deref() == Some(REVISION_CONFLICT)
        && let Some(conflict) = envelope
            .details
            .as_deref()
            .and_then(|details| serde_json::from_str::<KnowledgeRevisionConflict>(details).ok())
    {
        return KnowledgeClientError::RevisionConflict(conflict);
    }
    if envelope.error_key.as_deref() == Some(SLUG_TAKEN) {
        return KnowledgeClientError::SlugTaken {
            message: envelope.message,
        };
    }
    KnowledgeClientError::Refused {
        status,
        key: envelope.error_key,
        message: envelope.message,
    }
}

fn segment(value: &str) -> String {
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
