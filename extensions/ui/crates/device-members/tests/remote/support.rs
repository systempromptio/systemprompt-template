//! An in-memory relay, a real engine over an in-memory store, and a scripted
//! phone built from the protocol crate's phone side.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use systemprompt::device::secure::MemorySealer;
use systemprompt::engine::config::{Layout, Paths};
use systemprompt::engine::llm::HttpTransport;
use systemprompt::engine::mcp::ClientInfo;
use systemprompt::engine::run::{Engine, EngineOptions, ExtensionSet, Governor};
use systemprompt::engine::store::Store;
use systemprompt::harness::extension::BackgroundService;
use systemprompt::harness::governance::Governance;
use systemprompt::identifiers::{AccountId, HostId};
use systemprompt::models::session::{NewSession, Session};
use systemprompt::remote_protocol::RemoteProtocol;
use systemprompt::remote_protocol::error::{RemoteError, RemoteResult};
use systemprompt::remote_protocol::mux::{MuxEvent, StreamHeaders};
use systemprompt::remote_protocol::peer::Peer;
use systemprompt::remote_protocol::phone::PhoneChannel;
use systemprompt::remote_protocol::socket::RelayLink;
use systemprompt::remote_wire::PeerId;
use systemprompt::traits::{CancellationToken, OwnedTask};
use systemprompt_device_members::remote::{
    DeskStatus, MintedPairing, RelayAccount, RelayDeviceRow, RelayFrame, RelayPeerKind,
    RelaySocket, RemoteDeskError, RemoteDeskHandle, RemoteDeskHost, RemoteDeskService,
};
use tokio::sync::mpsc;

pub(crate) const INSTANCE: &str = "https://demo.example";
pub(crate) const RELAY_TOKEN: &str = "sprp1_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
const WAIT: Duration = Duration::from_secs(10);

pub(crate) fn now() -> u64 {
    u64::try_from(chrono::Utc::now().timestamp_millis()).unwrap()
}

/// The relay as a pair of channels the test holds the far end of.
#[derive(Debug, Default)]
pub(crate) struct MemoryRelay {
    account: Option<AccountId>,
    to_desktop: Mutex<Option<mpsc::Sender<RelayFrame>>>,
    from_desktop: Mutex<Option<mpsc::UnboundedReceiver<Vec<u8>>>>,
    pub(crate) phone: Mutex<Option<PeerId>>,
    pub(crate) revoked: Mutex<Vec<String>>,
}

impl MemoryRelay {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            account: Some(AccountId::new("account-1")),
            ..Self::default()
        })
    }

    pub(crate) fn phone_socket(&self) -> PhoneSocket {
        PhoneSocket {
            to_desktop: self.to_desktop.lock().unwrap().clone().unwrap(),
            from_desktop: self.from_desktop.lock().unwrap().take().unwrap(),
        }
    }

    pub(crate) fn give_back(&self, socket: PhoneSocket) {
        *self.from_desktop.lock().unwrap() = Some(socket.from_desktop);
    }

    pub(crate) async fn tell_desktop(&self, bytes: Vec<u8>) {
        let sender = self.to_desktop.lock().unwrap().clone().unwrap();
        sender.send(RelayFrame::Message(bytes)).await.unwrap();
    }
}

#[async_trait]
impl RelayAccount for MemoryRelay {
    fn account(&self) -> &AccountId {
        self.account.as_ref().unwrap()
    }

    fn instance(&self) -> &str {
        INSTANCE
    }

    async fn mint(&self) -> Result<MintedPairing, RemoteDeskError> {
        Ok(MintedPairing {
            token: RELAY_TOKEN.to_owned(),
            expires_ms: now() + 60_000,
        })
    }

    async fn devices(&self) -> Result<Vec<RelayDeviceRow>, RemoteDeskError> {
        let phone = *self.phone.lock().unwrap();
        Ok(phone
            .map(|peer_id| RelayDeviceRow {
                id: "device-7".to_owned(),
                kind: RelayPeerKind::Phone,
                peer_id,
                name: "Pixel".to_owned(),
                online: true,
            })
            .into_iter()
            .collect())
    }

    async fn revoke(&self, device: &RelayDeviceRow) -> Result<(), RemoteDeskError> {
        self.revoked.lock().unwrap().push(device.id.clone());
        Ok(())
    }

    async fn dial(&self, _peer: PeerId) -> Result<RelaySocket, RemoteDeskError> {
        let (outbound, from_desktop) = mpsc::unbounded_channel();
        let (to_desktop, inbound) = mpsc::channel(256);
        *self.to_desktop.lock().unwrap() = Some(to_desktop);
        *self.from_desktop.lock().unwrap() = Some(from_desktop);
        Ok(RelaySocket {
            outbound,
            inbound,
            pump: None,
        })
    }
}

/// The phone's end of the in-memory relay.
pub(crate) struct PhoneSocket {
    to_desktop: mpsc::Sender<RelayFrame>,
    from_desktop: mpsc::UnboundedReceiver<Vec<u8>>,
}

impl RelayLink for PhoneSocket {
    async fn send(&mut self, bytes: Vec<u8>) -> RemoteResult<()> {
        self.to_desktop
            .send(RelayFrame::Message(bytes))
            .await
            .map_err(|_closed| RemoteError::closed("relay:1006"))
    }

    async fn receive(&mut self) -> RemoteResult<Vec<u8>> {
        self.from_desktop
            .recv()
            .await
            .ok_or_else(|| RemoteError::closed("relay:1006"))
    }
}

pub(crate) fn protocol() -> RemoteProtocol {
    RemoteProtocol::new(b"harness-tests".to_vec(), "harness-tests://pair#")
}

pub(crate) fn engine(root: &Path, cancel: &CancellationToken) -> Engine {
    crate::tls::install_crypto_provider();
    let governor: Arc<dyn Governor> = Governance::new(cancel, HostId::new("harness"));
    Engine::new(EngineOptions {
        paths: Paths {
            home: root.join("home"),
            data: root.join("data"),
            config: root.join("config"),
            cache: root.join("cache"),
            state: root.join("state"),
            tmp: root.join("tmp"),
        },
        layout: Layout::new(".harness", "harness.json"),
        store: Store::open_in_memory().unwrap(),
        governor,
        transport: Arc::new(HttpTransport::new().unwrap()),
        client_info: ClientInfo::new("harness-test", "0"),
        search_path: Some(OsString::new()),
        path_ext: None,
        extensions: ExtensionSet::default(),
        lsp_client_name: None,
    })
    .unwrap()
}

/// A desktop with remote control on, connected to the in-memory relay.
pub(crate) struct Desk {
    pub(crate) handle: RemoteDeskHandle,
    pub(crate) relay: Arc<MemoryRelay>,
    pub(crate) engine: Engine,
    pub(crate) session: Session,
    _cancel: CancellationToken,
    _service: OwnedTask<()>,
    _dir: tempfile::TempDir,
}

impl Desk {
    pub(crate) async fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let cancel = CancellationToken::new();
        let engine = engine(dir.path(), &cancel);
        let store = engine.store();
        let project = store.ensure_project(dir.path(), "demo").unwrap();
        let session = store
            .create_session(NewSession {
                project_id: project.id,
                parent_id: None,
                directory: dir.path().to_path_buf(),
                title: "Release notes".to_owned(),
                agent: None,
                model: None,
                permission: None,
                metadata: serde_json::Map::new(),
            })
            .unwrap();
        let handle = RemoteDeskHandle::default();
        let state = dir.path().join("remote");
        handle.attach_state(&state).unwrap();
        handle
            .attach_host(
                &state,
                RemoteDeskHost {
                    engine: engine.clone(),
                    sealer: Arc::new(MemorySealer::for_tests()),
                    name: "Studio".to_owned(),
                    protocol: protocol(),
                },
            )
            .unwrap();
        let relay = MemoryRelay::new();
        handle.follow(Arc::<MemoryRelay>::clone(&relay));
        handle.set_enabled(true).unwrap();
        let service = RemoteDeskService::new(handle.clone());
        let token = cancel.clone();
        let running = OwnedTask::spawn("remote desk under test", async move {
            service.run(token).await;
        });
        let desk = Self {
            handle,
            relay,
            engine,
            session,
            _cancel: cancel,
            _service: running,
            _dir: dir,
        };
        desk.until(|desk| desk.handle.view().status == DeskStatus::Connected)
            .await;
        desk
    }

    pub(crate) async fn until(&self, done: impl Fn(&Self) -> bool + Send) {
        tokio::time::timeout(WAIT, async move {
            while !done(self) {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
    }
}

/// What a phone heard on one stream.
#[derive(Debug, Default)]
pub(crate) struct Heard {
    pub(crate) status: Option<u16>,
    pub(crate) body: Vec<u8>,
    pub(crate) done: bool,
}

impl Heard {
    pub(crate) fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap()
    }

    pub(crate) fn lines(&self) -> Vec<serde_json::Value> {
        self.body
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| serde_json::from_slice(line).unwrap())
            .collect()
    }
}

/// A scripted phone: the protocol crate's phone side over the relay.
pub(crate) struct PhoneEnd {
    pub(crate) socket: PhoneSocket,
    pub(crate) peer: Peer,
    pub(crate) channel: PhoneChannel,
    pub(crate) streams: HashMap<u32, Heard>,
}

impl PhoneEnd {
    pub(crate) async fn flush(&mut self) {
        let sealed = self.peer.flush(now()).unwrap();
        for bytes in self.channel.seal_all(sealed) {
            self.socket.send(bytes).await.unwrap();
        }
    }

    pub(crate) async fn fetch(&mut self, method: &str, path: &str, body: Option<&[u8]>) -> u32 {
        let mux = self.peer.mux_mut();
        let stream = mux
            .fetch(method, path, StreamHeaders::new(), body.is_some())
            .unwrap();
        if let Some(body) = body {
            mux.write(stream, body).unwrap();
            mux.finish(stream).unwrap();
        }
        self.flush().await;
        stream
    }

    fn heard(&mut self, event: MuxEvent) {
        match event {
            MuxEvent::Head { stream, head } => {
                self.streams.entry(stream).or_default().status = Some(head.status);
            },
            MuxEvent::Data { stream, chunk } => {
                self.peer.mux_mut().consumed(stream, chunk.cost);
                self.streams
                    .entry(stream)
                    .or_default()
                    .body
                    .extend_from_slice(&chunk.payload);
            },
            MuxEvent::Finished { stream } | MuxEvent::Failed { stream, .. } => {
                self.streams.entry(stream).or_default().done = true;
            },
            _ => {},
        }
    }

    pub(crate) async fn until(&mut self, done: impl Fn(&Self) -> bool + Send) {
        tokio::time::timeout(WAIT, async move {
            while !done(self) {
                let bytes = self.socket.receive().await.unwrap();
                for back in self.channel.deliver(&mut self.peer, &bytes, now()).unwrap() {
                    self.socket.send(back).await.unwrap();
                }
                while let Some(event) = self.peer.mux_mut().poll_event() {
                    self.heard(event);
                }
                let acks = self.peer.ack_if_due(now()).unwrap();
                for bytes in self.channel.seal_all(acks) {
                    self.socket.send(bytes).await.unwrap();
                }
            }
        })
        .await
        .unwrap();
    }

    pub(crate) fn stream(&self, stream: u32) -> &Heard {
        &self.streams[&stream]
    }

    pub(crate) fn finished(&self, stream: u32) -> bool {
        self.streams.get(&stream).is_some_and(|heard| heard.done)
    }
}
