//! The applied account's relay over HTTP and a WebSocket.
//!
//! Every call carries the account's session token; a 401 asks the account
//! for a fresh one and tries once more. The desktop socket is
//! `/api/v1/relay/desktop` with the token and the desktop's peer id in
//! `x-relay-peer`.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use futures::{SinkExt, StreamExt};
use reqwest::{Method, StatusCode};
use serde::Deserialize;
use systemprompt::device::client::{CredentialSource, Freshness};
use systemprompt::identifiers::AccountId;
use systemprompt::remote_protocol::socket::{PEER_HEADER, RELAY_BASE_PATH, RelayEnd, relay_url};
use systemprompt::remote_wire::PeerId;
use systemprompt::traits::OwnedTask;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;

use super::error::RemoteDeskError;
use super::relay::{MintedPairing, RelayAccount, RelayDeviceRow, RelayFrame, RelaySocket};

const REUSE_MARGIN: Duration = Duration::from_secs(60);
const INBOUND_DEPTH: usize = 256;
const ABNORMAL: u16 = 1006;
const AUTHORIZATION: &str = "authorization";

#[derive(Debug, Deserialize)]
struct Minted {
    token: String,
    expires_at: DateTime<Utc>,
}

/// One account's relay on its instance.
#[derive(Clone)]
pub struct InstanceRelay {
    account: AccountId,
    instance: String,
    http: reqwest::Client,
    credentials: Arc<dyn CredentialSource>,
}

impl std::fmt::Debug for InstanceRelay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InstanceRelay")
            .field("account", &self.account)
            .field("instance", &self.instance)
            .finish_non_exhaustive()
    }
}

impl InstanceRelay {
    pub fn new(
        account: AccountId,
        instance: &str,
        http: reqwest::Client,
        credentials: Arc<dyn CredentialSource>,
    ) -> Self {
        Self {
            account,
            instance: instance.trim_end_matches('/').to_owned(),
            http,
            credentials,
        }
    }

    async fn bearer(&self, fresh: bool) -> Result<String, RemoteDeskError> {
        let freshness = if fresh {
            Freshness::Fresh
        } else {
            Freshness::ValidFor(REUSE_MARGIN)
        };
        let jwt = self.credentials.jwt(freshness).await.map_err(|error| {
            tracing::info!(%error, "no session token for the relay");
            RemoteDeskError::Credentials
        })?;
        Ok(format!("Bearer {}", jwt.expose()))
    }

    async fn call(&self, method: Method, path: &str) -> Result<Vec<u8>, RemoteDeskError> {
        let url = format!("{}{RELAY_BASE_PATH}{path}", self.instance);
        for fresh in [false, true] {
            let bearer = self.bearer(fresh).await?;
            let response = self
                .http
                .request(method.clone(), &url)
                .header(AUTHORIZATION, bearer)
                .send()
                .await
                .map_err(RemoteDeskError::Network)?;
            let status = response.status();
            if status == StatusCode::UNAUTHORIZED && !fresh {
                self.credentials.rejected().await;
                continue;
            }
            if !status.is_success() {
                return Err(RemoteDeskError::Relay {
                    status: status.as_u16(),
                });
            }
            let body = response.bytes().await.map_err(RemoteDeskError::Network)?;
            return Ok(body.to_vec());
        }
        Err(RemoteDeskError::Relay {
            status: StatusCode::UNAUTHORIZED.as_u16(),
        })
    }
}

#[async_trait]
impl RelayAccount for InstanceRelay {
    fn account(&self) -> &AccountId {
        &self.account
    }

    fn instance(&self) -> &str {
        &self.instance
    }

    async fn mint(&self) -> Result<MintedPairing, RemoteDeskError> {
        let body = self.call(Method::POST, "/pairings").await?;
        let minted: Minted = serde_json::from_slice(&body)?;
        Ok(MintedPairing {
            token: minted.token,
            expires_ms: minted.expires_at.timestamp_millis().max(0).unsigned_abs(),
        })
    }

    async fn devices(&self) -> Result<Vec<RelayDeviceRow>, RemoteDeskError> {
        let body = self.call(Method::GET, "/devices").await?;
        Ok(serde_json::from_slice(&body)?)
    }

    async fn revoke(&self, device: &RelayDeviceRow) -> Result<(), RemoteDeskError> {
        self.call(Method::DELETE, &format!("/devices/{}", device.id))
            .await
            .map(|_body| ())
    }

    async fn dial(&self, peer: PeerId) -> Result<RelaySocket, RemoteDeskError> {
        let url = relay_url(&self.instance, RelayEnd::Desktop);
        let bearer = self.bearer(false).await?;
        let socket_error = |error| RemoteDeskError::Socket(Box::new(error));
        let mut request = url.into_client_request().map_err(socket_error)?;
        let header = |value: String| {
            HeaderValue::from_str(&value).map_err(|_invalid| RemoteDeskError::Credentials)
        };
        request.headers_mut().insert(AUTHORIZATION, header(bearer)?);
        request
            .headers_mut()
            .insert(PEER_HEADER, header(peer.to_hex())?);
        let (stream, _response) = tokio_tungstenite::connect_async(request)
            .await
            .map_err(socket_error)?;
        let (outbound, to_socket) = mpsc::unbounded_channel();
        let (from_socket, inbound) = mpsc::channel(INBOUND_DEPTH);
        let pump = OwnedTask::spawn("remote relay socket", pump(stream, to_socket, from_socket));
        Ok(RelaySocket {
            outbound,
            inbound,
            pump: Some(pump),
        })
    }
}

type Stream =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn pump(
    mut stream: Stream,
    mut to_socket: mpsc::UnboundedReceiver<Vec<u8>>,
    from_socket: mpsc::Sender<RelayFrame>,
) {
    let code = loop {
        tokio::select! {
            out = to_socket.recv() => {
                let Some(bytes) = out else {
                    if let Err(error) = stream.close(None).await {
                        tracing::debug!(%error, "the relay socket did not close cleanly");
                    }
                    break 1000;
                };
                if let Err(error) = stream.send(Message::Binary(bytes.into())).await {
                    tracing::info!(%error, "the relay socket failed to send");
                    break ABNORMAL;
                }
            },
            inbound = stream.next() => match inbound {
                Some(Ok(Message::Binary(bytes))) => {
                    if from_socket.send(RelayFrame::Message(bytes.to_vec())).await.is_err() {
                        break 1000;
                    }
                },
                Some(Ok(Message::Close(frame))) => break frame.map_or(ABNORMAL, |frame| u16::from(frame.code)),
                Some(Ok(_)) => {},
                Some(Err(error)) => {
                    tracing::info!(%error, "the relay socket failed");
                    break ABNORMAL;
                },
                None => break ABNORMAL,
            },
        }
    };
    if from_socket.send(RelayFrame::Closed(code)).await.is_err() {
        tracing::debug!(code, "the relay socket closed after its tunnel");
    }
}
