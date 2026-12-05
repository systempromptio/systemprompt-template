//! The desktop end of the phase proof: a real engine whose model is a script,
//! the remote control member on it, and the relay reached over
//! HTTP and a WebSocket with the owner's token.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use bytes::Bytes;
use serde_json::{Value, json};
use systemprompt::device::client::{CredentialError, CredentialSource, Freshness};
use systemprompt::device::protocol::secret::Jwt;
use systemprompt::device::secure::MemorySealer;
use systemprompt::engine::config::{Layout, Paths};
use systemprompt::engine::llm::{ChatCodec, HttpRequest, HttpResponse, Transport, TransportError};
use systemprompt::engine::mcp::ClientInfo;
use systemprompt::engine::run::{
    Answer, EnabledExtensions, Endpoint, Engine, EngineOptions, ExtensionSet, GovernError,
    Governor, McpSpec, ModelCall, ResponseAction, StoreArtifacts, StoreTodos, ToolCall, Usage,
    Verdict, artifact, question, todo,
};
use systemprompt::engine::store::Store;
use systemprompt::harness::extension::BackgroundService;
use systemprompt::identifiers::AccountId;
use systemprompt::models::session::run::{ModelProtocolId, ModelSpec, Supports};
use systemprompt::models::session::{NewSession, Session};
use systemprompt::remote_protocol::RemoteProtocol;
use systemprompt::traits::{CancellationToken, OwnedTask};
use systemprompt_device_members::remote::{
    DeskStatus, InstanceRelay, RemoteDeskHandle, RemoteDeskHost, RemoteDeskService,
};
use url::Url;

pub(crate) const WAIT: Duration = Duration::from_secs(20);

/// The model behind the desktop's engine: canned streamed replies, in order,
/// and every request body it was sent.
#[derive(Default)]
pub(crate) struct ScriptedModel {
    replies: Mutex<VecDeque<String>>,
    pub(crate) requests: Mutex<Vec<Value>>,
}

impl ScriptedModel {
    pub(crate) fn with(replies: Vec<String>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into()),
            ..Self::default()
        })
    }

    pub(crate) fn sent(&self) -> Vec<Value> {
        self.requests.lock().unwrap().clone()
    }
}

#[async_trait]
impl Transport for ScriptedModel {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
        let body = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
        self.requests.lock().unwrap().push(body);
        let next = self.replies.lock().unwrap().pop_front();
        let text = next.unwrap_or_else(|| text_reply("(end of script)"));
        let chunks: Vec<Result<Bytes, TransportError>> = vec![Ok(Bytes::from(text))];
        Ok(HttpResponse {
            status: 200,
            headers: Vec::new(),
            body: Box::pin(futures::stream::iter(chunks)),
        })
    }
}

pub(crate) fn text_reply(text: &str) -> String {
    let delta =
        json!({"choices": [{"index": 0, "delta": {"content": text}, "finish_reason": null}]});
    let finish = json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}]});
    format!("data: {delta}\n\ndata: {finish}\n\ndata: [DONE]\n\n")
}

pub(crate) fn tool_reply(id: &str, name: &str, arguments: &Value) -> String {
    let call = json!({"choices": [{"index": 0, "delta": {"tool_calls": [{
        "index": 0, "id": id, "type": "function",
        "function": {"name": name, "arguments": arguments.to_string()}
    }]}, "finish_reason": null}]});
    let finish = json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "tool_calls"}]});
    format!("data: {call}\n\ndata: {finish}\n\ndata: [DONE]\n\n")
}

/// A governor that offers the scripted model and allows every tool.
struct OpenGovernor;

#[async_trait]
impl Governor for OpenGovernor {
    fn models(&self) -> Vec<ModelSpec> {
        vec![ModelSpec {
            cost: None,
            provider: None,
            id: "scripted".to_owned(),
            name: "Scripted".to_owned(),
            protocol: ModelProtocolId::new(ChatCodec::ID),
            context_window: 200_000,
            max_output: 4_096,
            supports: Supports {
                tool_calls: true,
                ..Supports::default()
            },
            effort: Vec::new(),
        }]
    }

    fn mcp_servers(&self) -> Vec<McpSpec> {
        Vec::new()
    }

    async fn authorize(&self, _call: &ModelCall) -> Result<Endpoint, GovernError> {
        Ok(Endpoint::new(Url::parse("http://model.test/v1").unwrap()))
    }

    async fn response(&self, _call: &ModelCall, _answer: Answer, _attempt: u32) -> ResponseAction {
        ResponseAction::Continue
    }

    async fn step_finished(&self, _call: &ModelCall, _usage: &Usage) {}

    async fn tool_before(&self, _call: &ToolCall) -> Verdict {
        Verdict::Allow
    }

    fn extensions(&self) -> Option<EnabledExtensions> {
        None
    }

    fn generation(&self) -> u64 {
        1
    }
}

/// The owner's session token, as the desktop's signed-in account hands it out.
struct OwnerToken(String);

#[async_trait]
impl CredentialSource for OwnerToken {
    async fn jwt(&self, _freshness: Freshness) -> Result<Jwt, CredentialError> {
        Ok(Jwt::new(self.0.clone()).unwrap())
    }

    async fn rejected(&self) {}
}

fn engine(root: &Path, model: Arc<ScriptedModel>) -> Engine {
    crate::tls::install_crypto_provider();
    let store = Store::open_in_memory().unwrap();
    let extensions = ExtensionSet::resolve([
        todo::extension(Arc::new(StoreTodos::new(store.clone()))),
        artifact::extension(Arc::new(StoreArtifacts::new(store.clone()))),
        question::extension(),
    ])
    .unwrap();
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
        store,
        governor: Arc::new(OpenGovernor),
        transport: model,
        client_info: ClientInfo::new("phase-proof", "0"),
        search_path: Some(OsString::new()),
        path_ext: None,
        extensions,
        lsp_client_name: None,
    })
    .unwrap()
}

/// The desktop: its engine with one session, and remote control connected to
/// the relay at `instance`.
pub(crate) struct Desktop {
    pub(crate) handle: RemoteDeskHandle,
    pub(crate) engine: Engine,
    pub(crate) session: Session,
    _cancel: CancellationToken,
    _service: OwnedTask<()>,
    _dir: tempfile::TempDir,
}

impl Desktop {
    pub(crate) async fn start(
        instance: &str,
        owner_token: String,
        model: Arc<ScriptedModel>,
    ) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("project");
        std::fs::create_dir_all(project.join(".git")).unwrap();
        let engine = engine(dir.path(), model);
        let store = engine.store();
        let found = store.ensure_project(&project, "release").unwrap();
        let session = store
            .create_session(NewSession {
                project_id: found.id,
                parent_id: None,
                directory: project,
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
        let host = RemoteDeskHost {
            engine: engine.clone(),
            sealer: Arc::new(MemorySealer::for_tests()),
            name: "Studio".to_owned(),
            protocol: protocol(),
        };
        handle.attach_host(&state, host).unwrap();
        crate::tls::install_crypto_provider();
        let relay = InstanceRelay::new(
            AccountId::new("ada"),
            instance,
            reqwest::Client::new(),
            Arc::new(OwnerToken(owner_token)),
        );
        handle.follow(Arc::new(relay));
        handle.set_enabled(true).unwrap();
        let cancel = CancellationToken::new();
        let service = RemoteDeskService::new(handle.clone());
        let token = cancel.clone();
        let running = OwnedTask::spawn("remote desk in the phase proof", async move {
            service.run(token).await;
        });
        let desktop = Self {
            handle,
            engine,
            session,
            _cancel: cancel,
            _service: running,
            _dir: dir,
        };
        until(|| desktop.handle.view().status == DeskStatus::Connected).await;
        desktop
    }
}

pub(crate) fn protocol() -> RemoteProtocol {
    RemoteProtocol::new(b"fixture-relay".to_vec(), "fixture://pair#")
}

pub(crate) async fn until(done: impl Fn() -> bool + Send) {
    tokio::time::timeout(WAIT, async move {
        while !done() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the condition held in time");
}
