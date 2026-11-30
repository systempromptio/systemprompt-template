//! The two halves of the bridge between the window and the tokio side:
//! what the live state asks the services to do ([`Effect`]) and what comes
//! back from them ([`Event`]). Both are plain data, so the reducer is
//! tested without a runtime or a window.

use std::path::PathBuf;

use systemprompt_device::accounts::{AccountsSnapshot, ProbeResult};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{KeyFingerprint, SignInOutcome, SyncStatus};
use systemprompt_engine::run::{EngineEvent, ModelSpec, PermissionAsk, PermissionId, Reply, RunStatus};
use systemprompt_engine::store::{Change, MessageWithParts, Session, SessionId};
use systemprompt_harness::client::screen::composer::Submission;

/// One session as read in one go: its row, its messages, the requests
/// waiting on the person and whether it runs.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub session: Option<Session>,
    pub messages: Vec<MessageWithParts>,
    pub permissions: Vec<PermissionAsk>,
    pub status: RunStatus,
}

/// A message to send: what the composer held and the model chosen for it.
#[derive(Debug, Clone)]
pub struct Outgoing {
    pub submission: Submission,
    pub model: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Effect {
    Probe(String),
    SignIn(String),
    CancelSignIn,
    Trust { account: AccountId, key: KeyFingerprint },
    ListSessions(PathBuf),
    Load(SessionId),
    LoadModels,
    // Why: a send from the home page creates the session, then sends to it.
    Start { directory: PathBuf, outgoing: Outgoing },
    Send { id: SessionId, directory: PathBuf, outgoing: Outgoing },
    Abort(SessionId),
    Reply { call: String, permission: PermissionId, reply: Reply },
}

#[derive(Debug, Clone)]
pub enum Event {
    Accounts(AccountsSnapshot),
    Sync(SyncStatus),
    Probed { address: String, result: ProbeResult },
    SignInEnded(SignInOutcome),
    Trusted(Result<(), String>),
    Sessions(Result<Vec<Session>, String>),
    Loaded { id: SessionId, result: Result<Loaded, String> },
    Changes(Vec<Change>),
    Engine(Vec<EngineEvent>),
    // Why: a feed fell behind and dropped items; what is open is read again.
    Lagged,
    Models(Vec<ModelSpec>),
    Started(Result<Session, String>),
    Sent { id: SessionId, result: Result<(), String> },
    Replied { call: String, accepted: bool },
}
