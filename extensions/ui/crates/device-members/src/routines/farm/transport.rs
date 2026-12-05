//! How a farm tool call travels: the [`FarmTransport`] contract and the
//! governed HTTP transport.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use reqwest::header::{ACCEPT, CONTENT_TYPE, RETRY_AFTER};
use systemprompt::device::client::{ClientError, CredentialSource, HttpClient, SpClient, with_jwt};
use systemprompt::device::protocol::Jwt;
use systemprompt::device::protocol::origin::resolve_instance_path;
use systemprompt::identifiers::McpServerId;
use url::Url;

use super::error::{FarmError, FarmRefusalKind, UnreachableCause};
use super::rpc::{MCP_PROTOCOL, read_answer, request_body};

// JSON: a tool's arguments, built from a typed request by `FarmClient`.
pub type FarmArguments = serde_json::Map<String, serde_json::Value>;

const FORBIDDEN_KEYS: [&str; 3] = ["value", "token", "pat"];
const DISPATCHED: &str = "cluster_unavailable";
const ANSWER_LIMIT: usize = 8 * 1024 * 1024;

/// Carries one farm tool call and answers its structured result.
///
/// Held as `dyn FarmTransport`, hence `#[async_trait]`.
#[async_trait]
pub trait FarmTransport: Send + Sync {
    async fn call(
        &self,
        tool: &'static str,
        arguments: FarmArguments,
    ) -> Result<FarmArguments, FarmError>;
}

/// How often and how long a call is tried again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FarmRetryPolicy {
    pub attempts: u32,
    pub longest_wait: Duration,
    pub timeout: Duration,
    pub step: Duration,
}

impl Default for FarmRetryPolicy {
    fn default() -> Self {
        Self {
            attempts: 3,
            longest_wait: Duration::from_secs(10),
            timeout: Duration::from_secs(40),
            step: Duration::from_millis(500),
        }
    }
}

/// Which MCP server is the farm, and how its calls are retried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarmConfig {
    pub server: McpServerId,
    pub policy: FarmRetryPolicy,
}

/// The farm behind the instance's Governance MCP proxy, with the account's JWT.
#[derive(Clone)]
pub struct GovernedFarm {
    url: Url,
    http: HttpClient,
    credentials: Arc<dyn CredentialSource>,
    policy: FarmRetryPolicy,
    counter: Arc<AtomicU64>,
}

impl std::fmt::Debug for GovernedFarm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GovernedFarm")
            .field("url", &self.url.as_str())
            .finish_non_exhaustive()
    }
}

struct FarmReply {
    status: u16,
    content_type: String,
    retry_after: Option<Duration>,
    body: Vec<u8>,
}

impl GovernedFarm {
    pub fn new(
        instance: &SpClient,
        http: HttpClient,
        credentials: Arc<dyn CredentialSource>,
        config: &FarmConfig,
    ) -> Result<Self, FarmError> {
        let path = format!("/api/v1/mcp/{}/mcp", config.server);
        let url = resolve_instance_path(instance.base(), &path)
            .map_err(|error| FarmError::Instance(ClientError::Origin(error)))?;
        Ok(Self {
            url,
            http,
            credentials,
            policy: config.policy,
            counter: Arc::new(AtomicU64::new(0)),
        })
    }

    async fn attempt(
        &self,
        tool: &'static str,
        arguments: &FarmArguments,
    ) -> Result<FarmArguments, FarmError> {
        let id = self.counter.fetch_add(1, Ordering::Relaxed) + 1;
        let body = request_body(id, tool, arguments);
        let reply = with_jwt(&*self.credentials, |jwt| self.send(body.clone(), jwt)).await?;
        interpret(&reply)?;
        read_answer(&reply.body, &reply.content_type, id)
    }

    async fn send(&self, body: Vec<u8>, jwt: Jwt) -> Result<FarmReply, ClientError> {
        let endpoint = "POST /api/v1/mcp/{server}/mcp";
        let unreachable = |error: reqwest::Error| ClientError::Unreachable {
            endpoint,
            cause: systemprompt::device::client::TransportFailure::Request(error.without_url()),
        };
        let response = self
            .http
            .reqwest()
            .post(self.url.clone())
            .bearer_auth(jwt.expose())
            .header(CONTENT_TYPE, "application/json")
            .header(ACCEPT, "application/json, text/event-stream")
            .header("mcp-protocol-version", MCP_PROTOCOL)
            .timeout(self.policy.timeout)
            .body(body)
            .send()
            .await
            .map_err(unreachable)?;
        let status = response.status().as_u16();
        if status == 401 {
            return Err(ClientError::Unauthorized {
                endpoint,
                error_key: None,
            });
        }
        let header = |name| {
            response
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned)
        };
        let content_type = header(CONTENT_TYPE).unwrap_or_default();
        let retry_after = header(RETRY_AFTER)
            .and_then(|value| value.trim().parse::<u64>().ok())
            .map(Duration::from_secs);
        let bytes = response.bytes().await.map_err(unreachable)?;
        if bytes.len() > ANSWER_LIMIT {
            return Err(ClientError::InvalidInput {
                what: "the farm's answer is larger than the client reads",
            });
        }
        Ok(FarmReply {
            status,
            content_type,
            retry_after,
            body: bytes.to_vec(),
        })
    }

    fn delay(&self, error: &FarmError, tool: &str, tries: u32) -> Option<Duration> {
        if tries >= self.policy.attempts {
            return None;
        }
        let FarmError::Unreachable { cause } = error else {
            return None;
        };
        let backoff = self.policy.step.saturating_mul(tries);
        match cause {
            UnreachableCause::RateLimited { retry_after } => {
                let wait = retry_after.unwrap_or(Duration::from_secs(1));
                (wait <= self.policy.longest_wait).then_some(wait)
            },
            UnreachableCause::Gateway { .. } => is_read(tool).then_some(backoff),
            UnreachableCause::Retryable { code } => {
                (is_read(tool) || code != DISPATCHED).then_some(backoff)
            },
            UnreachableCause::Timeout | UnreachableCause::Network => None,
        }
    }
}

#[async_trait]
impl FarmTransport for GovernedFarm {
    async fn call(
        &self,
        tool: &'static str,
        arguments: FarmArguments,
    ) -> Result<FarmArguments, FarmError> {
        if carries_secret(&arguments) {
            return Err(FarmError::SecretArgument);
        }
        let mut tries = 1;
        loop {
            match self.attempt(tool, &arguments).await {
                Err(error) => match self.delay(&error, tool, tries) {
                    Some(wait) => {
                        tracing::debug!(tool, code = error.code(), tries, "farm call tried again");
                        tokio::time::sleep(wait).await;
                        tries += 1;
                    },
                    None => return Err(error),
                },
                answer @ Ok(_) => return answer,
            }
        }
    }
}

fn interpret(reply: &FarmReply) -> Result<(), FarmError> {
    let status = reply.status;
    let refused = |code: String, kind| FarmError::Refused {
        code,
        kind,
        field: None,
    };
    match status {
        200..=299 => Ok(()),
        429 => Err(FarmError::Unreachable {
            cause: UnreachableCause::RateLimited {
                retry_after: reply.retry_after,
            },
        }),
        503 if String::from_utf8_lossy(&reply.body).contains("service_not_running") => {
            Err(FarmError::Revoked {
                code: "service_not_running".to_owned(),
            })
        },
        413 => Err(refused("too_large".to_owned(), FarmRefusalKind::Invalid)),
        500..=599 => Err(FarmError::Unreachable {
            cause: UnreachableCause::Gateway { status },
        }),
        _ => Err(refused(format!("http_{status}"), FarmRefusalKind::Failed)),
    }
}

fn is_read(tool: &str) -> bool {
    tool.starts_with("farm_get_") || tool.starts_with("farm_list_") || tool == "farm_whoami"
}

pub(crate) fn carries_secret(arguments: &FarmArguments) -> bool {
    arguments.iter().any(|(key, value)| {
        FORBIDDEN_KEYS.contains(&key.to_lowercase().as_str()) || value_carries_secret(value)
    })
}

// JSON: any value of a tool's arguments, searched for credential-shaped keys.
fn value_carries_secret(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => carries_secret(map),
        serde_json::Value::Array(items) => items.iter().any(value_carries_secret),
        _ => false,
    }
}
