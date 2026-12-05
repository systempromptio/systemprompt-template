//! [`CloudChats`]: the cloud chats routes, at the root the host configures, over
//! HTTP with the account's JWT.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;
use std::time::Duration;

use reqwest::Method;
use reqwest::header::{ACCEPT, CONTENT_TYPE, IF_MATCH};
use serde::Serialize;
use serde::de::DeserializeOwned;
use systemprompt::device::client::{
    ClientError, CredentialSource, HttpClient, SpClient, TransportFailure, with_jwt,
};
use systemprompt::device::protocol::Jwt;
use systemprompt::device::protocol::origin::resolve_instance_path;
use url::Url;

use super::error::ChatsError;
use super::ids::ChatThreadId;
use super::log::ChatLogStream;

const ENDPOINT: &str = "chats API";
const TIMEOUT: Duration = Duration::from_secs(30);

/// One account's cloud chats over HTTP. Cheap to clone.
#[derive(Clone)]
pub struct CloudChats {
    base: Url,
    http: HttpClient,
    credentials: Arc<dyn CredentialSource>,
}

impl std::fmt::Debug for CloudChats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CloudChats")
            .field("base", &self.base.as_str())
            .finish_non_exhaustive()
    }
}

pub(super) struct Exchange {
    pub(super) method: Method,
    pub(super) url: Url,
    pub(super) body: Option<Vec<u8>>,
    pub(super) revision: Option<i64>,
}

impl CloudChats {
    pub fn new(
        instance: &SpClient,
        chats_path: &str,
        http: HttpClient,
        credentials: Arc<dyn CredentialSource>,
    ) -> Result<Self, ChatsError> {
        let base = resolve_instance_path(instance.base(), chats_path)
            .map_err(|error| ChatsError::Instance(ClientError::Origin(error)))?;
        Ok(Self {
            base,
            http,
            credentials,
        })
    }

    pub(super) fn url(
        &self,
        segments: &[&str],
        query: &[(&str, String)],
    ) -> Result<Url, ChatsError> {
        if segments
            .iter()
            .any(|segment| segment.is_empty() || *segment == "." || *segment == "..")
        {
            return Err(ChatsError::Protocol {
                what: "an id in the path is empty or relative",
            });
        }
        let mut url = self.base.clone();
        url.path_segments_mut()
            .map_err(|()| ChatsError::Protocol {
                what: "the instance URL cannot carry a path",
            })?
            .pop_if_empty()
            .extend(segments);
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }
        Ok(url)
    }

    pub(super) async fn exchange(&self, call: Exchange) -> Result<(u16, Vec<u8>), ChatsError> {
        let call = &call;
        let (status, body) = with_jwt(&*self.credentials, |jwt| self.send(call, jwt)).await?;
        if (200..300).contains(&status) {
            Ok((status, body))
        } else {
            Err(ChatsError::from_refusal(status, &body))
        }
    }

    async fn send(&self, call: &Exchange, jwt: Jwt) -> Result<(u16, Vec<u8>), ClientError> {
        let mut request = self
            .http
            .reqwest()
            .request(call.method.clone(), call.url.clone())
            .bearer_auth(jwt.expose())
            .header(ACCEPT, "application/json")
            .timeout(TIMEOUT);
        if let Some(revision) = call.revision {
            request = request.header(IF_MATCH, format!("\"{revision}\""));
        }
        if let Some(body) = &call.body {
            request = request
                .header(CONTENT_TYPE, "application/json")
                .body(body.clone());
        }
        let response = request.send().await.map_err(unreachable)?;
        let status = response.status().as_u16();
        if status == 401 {
            return Err(ClientError::Unauthorized {
                endpoint: ENDPOINT,
                error_key: None,
            });
        }
        let body = response.bytes().await.map_err(unreachable)?;
        Ok((status, body.to_vec()))
    }

    pub(super) async fn json<T: DeserializeOwned>(&self, call: Exchange) -> Result<T, ChatsError> {
        let (_, body) = self.exchange(call).await?;
        serde_json::from_slice(&body).map_err(|_unreadable| ChatsError::Protocol {
            what: "the answer does not have the shape of its route",
        })
    }

    pub async fn follow(&self, id: &ChatThreadId, after: i64) -> Result<ChatLogStream, ChatsError> {
        let url = self.url(
            &["threads", id.as_str(), "log"],
            &[("after", after.to_string()), ("follow", "1".to_owned())],
        )?;
        let url = &url;
        let response = with_jwt(&*self.credentials, |jwt| async move {
            let response = self
                .http
                .reqwest()
                .get(url.clone())
                .bearer_auth(jwt.expose())
                .header(ACCEPT, "text/event-stream")
                .send()
                .await
                .map_err(unreachable)?;
            if response.status().as_u16() == 401 {
                return Err(ClientError::Unauthorized {
                    endpoint: ENDPOINT,
                    error_key: None,
                });
            }
            Ok(response)
        })
        .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            let body = response
                .bytes()
                .await
                .map(|bytes| bytes.to_vec())
                .unwrap_or_default();
            return Err(ChatsError::from_refusal(status, &body));
        }
        Ok(ChatLogStream::new(response, after))
    }
}

fn unreachable(error: reqwest::Error) -> ClientError {
    ClientError::Unreachable {
        endpoint: ENDPOINT,
        cause: TransportFailure::Request(error.without_url()),
    }
}

pub(super) fn encoded<T: Serialize>(value: &T) -> Result<Option<Vec<u8>>, ChatsError> {
    serde_json::to_vec(value)
        .map(Some)
        .map_err(|_unencodable| ChatsError::Protocol {
            what: "the request body does not encode",
        })
}
