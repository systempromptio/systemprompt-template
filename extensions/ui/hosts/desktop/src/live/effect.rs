//! The two halves of the bridge between the window and the tokio side: what the
//! live state asks the services to do ([`Effect`]) and what comes back from
//! them ([`Event`]).
//!
//! Both are plain data, so the reducer is tested without a runtime or a window.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use systemprompt_device::accounts::{AccountsSnapshot, ProbeResult};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{KeyFingerprint, SignInOutcome, SyncStatus};
use systemprompt_engine::run::{
    EngineEvent, PermissionAsk, PermissionId, QuestionId, Reply, RunStatus,
};
use systemprompt_engine::store::{Change, SessionId};
use systemprompt_harness::client::screen::composer::Submission;
use systemprompt_harness::client::screen::destinations::DestinationsModel;
use systemprompt_models::bridge::clients::DiscoveryClients;
use systemprompt_models::session::run::{ModelSpec, QuestionAsk};
use systemprompt_models::session::{MessageWithParts, Session};
use systemprompt_update::UpdateError;

use super::Prefs;
use super::attachments::{ComposerEffect, ComposerEvent};
use super::destinations::brain::{BrainEffect, BrainEvent};
use super::destinations::drive::{DriveEffect, DriveEvent};
use super::destinations::governance::{GovernanceEffect, GovernanceEvent};
use super::destinations::notifications::{NoticeEffect, NoticeEvent};
use super::edits::{EditsEffect, EditsEvent};
use super::error::LiveError;
use super::publishing::{PublishingEffect, PublishingEvent};
use super::rules::{RulesEffect, RulesEvent};
use super::settings_agents::{CatalogEffect, CatalogEvent};
use super::settings_servers::{ServersEffect, ServersEvent};
use super::update::{UpdateEffect, UpdateEvent};
use super::work::{WorkEffect, WorkEvent};

/// One session as read in one go: its row, its messages, the requests
/// and questions waiting on the person and whether it runs.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub session: Option<Session>,
    pub messages: Vec<MessageWithParts>,
    pub permissions: Vec<PermissionAsk>,
    pub questions: Vec<QuestionAsk>,
    pub status: RunStatus,
}

/// The project's sessions as listed at startup: the roots, and the
/// subagent sessions under them, so an expanded parent shows its children.
#[derive(Debug, Clone, Default)]
pub struct Listed {
    pub roots: Vec<Session>,
    pub children: Vec<Session>,
}

/// A message to send: what the composer held and the model chosen for it.
#[derive(Debug, Clone)]
pub struct Outgoing {
    pub submission: Submission,
    pub model: Option<String>,
    pub effort: Option<systemprompt_models::session::run::EffortLevel>,
}

#[derive(Debug, Clone)]
pub enum Effect {
    // Why: the working pane's binding, documents, proposals, artifacts and forms.
    Work(WorkEffect),
    Platform(super::platform_requests::PlatformEffect),
    // Why: one Drive client call from the browser or the workspace, and one
    // file upload with its progress.
    DriveAction(super::drive::actions::DriveRequest),
    DriveUpload(super::drive::actions::DriveUploadJob),
    // Why: the Drive views' watch timer and upload file dialog.
    DriveUi(super::drive::ui::DriveUiEffect),
    // Why: the open document's live edit session: join, push, the live
    // channel, presence and the caret, leave, and the session's timer.
    DriveEdit(super::drive::edit::EditEffect),
    // Why: the open session's changed files, revert, restore and rename.
    Edits(EditsEffect),
    // Why: the composer's files, paste and lists.
    Composer(ComposerEffect),
    // Why: the local sessions this device publishes to the instance.
    Publishing(PublishingEffect),
    // Why: the notifications inbox's reads and marks.
    Notifications(NoticeEffect),
    // Why: the Brain page's reads and decisions.
    Brain(BrainEffect),
    // Why: the Governance page's read of the rules and decisions.
    Governance(GovernanceEffect),
    // Why: the Drive page's reads, links and sync.
    Drive(DriveEffect),
    // Why: the Messages destination's calls.
    Members(super::members::MemberEffect),
    // Why: the Scheduled page's reads and writes of the routines store.
    Scheduled(super::scheduled::ScheduledEffect),
    // Why: the runs views' farm calls and the plans' file changes.
    Desks(super::scheduled::desks::DesksEffect),
    // Why: the instances' ledger, probes, sign-ins again, switch and removal.
    Instances(super::accounts::InstancesEffect),
    // Why: remote control's switch, pairing code, renames, revokes and countdown.
    Remote(super::remote::RemoteEffect),
    // Why: Settings' read and writes of the permission rules.
    Rules(RulesEffect),
    // Why: Settings' read of the MCP servers the engine runs.
    Servers(ServersEffect),
    // Why: Settings' read of the agents and skills and its default agent's save.
    Catalog(CatalogEffect),
    // Why: the desktop update's checks, download, install and timer.
    Update(UpdateEffect),
    // Why: the bound on the first sync after sign-in, by its round.
    SyncWait(u64),
    Probe(String),
    // Why: the app update the instance at this address serves, fetched,
    // verified and handed to the installer.
    FloorUpdate(String),
    SignIn(String),
    CancelSignIn,
    Trust {
        account: AccountId,
        key: KeyFingerprint,
    },
    // Why: what the signed-in instance's discovery says it admits.
    Discover(String),
    // Why: the discovery asked again after a probe stated nothing; the
    // number is the attempt, which sets the wait before it.
    DiscoverAgain(String, u32),
    SyncNow,
    ListSessions(PathBuf),
    // Why: the system's folder dialog, for the project the sessions belong to.
    ChooseProject,
    // Why: the system's folder dialog, for the folder the Drive syncs into.
    ChooseDriveFolder,
    // Why: focus goes to the composer's input, with no ring, when the window
    // opens and on an empty session (NF-29).
    FocusInput,
    // Why: focus goes to the request that took the composer's place.
    FocusDock,
    // Why: focus goes to the deny reason's field as its stage opens, by a
    // press as by a key, so typing lands in it.
    FocusReason(String),
    Load(SessionId),
    LoadModels,
    // Why: a send from the home page creates the session, then sends to it.
    Start {
        directory: PathBuf,
        outgoing: Outgoing,
    },
    Send {
        id: SessionId,
        directory: PathBuf,
        outgoing: Outgoing,
    },
    Abort(SessionId),
    Reply {
        call: String,
        permission: PermissionId,
        reply: Reply,
    },
    // Why: `None` dismisses the question; the engine tells the model so.
    Answer {
        call: String,
        question: QuestionId,
        answers: Option<Vec<Vec<String>>>,
    },
    // Why: the session menu's actions; a delete goes out only once confirmed.
    Compact(SessionId),
    Delete(SessionId),
    // Why: Settings' Sign out, for the active account.
    SignOut(AccountId),
    // Why: the window file written as a setting changes, not only at quit.
    SavePrefs(Prefs),
    // Why: text for the system clipboard (Settings' Copy diagnostics).
    Copy(String),
    // Why: the Quit command, which ends the app as its menu would.
    Quit,
    // Why: the window in and out of full screen, through Rune's own toggle.
    ToggleFullScreen,
    // Why: the folder the window's log is written to, in the file manager.
    RevealLogs,
    // Why: the toast queue keeps no clock; the window is woken when the
    // next shown toast's time is up.
    WakeToasts(Duration),
    // Why: a message's Copy reads Copied for a moment; the window is woken
    // to clear it.
    ForgetCopied(String),
    // Why: a streaming thought's running time moves a second at a time.
    TickThinking,
    // Why: kept artifacts' record, Drive writes and live-page calls.
    Kept(super::artifact::kept::KeptFx),
    // Why: the transcript scrolled to a row by its key.
    RevealRow(String),
}

#[derive(Debug, Clone)]
pub enum Event {
    Work(WorkEvent),
    Platform(super::platform_requests::PlatformEvent),
    DriveAction(super::drive::actions::DriveAnswer),
    DriveUi(super::drive::ui::DriveUiEvent),
    DriveEdit(super::drive::edit::EditEvent),
    Edits(EditsEvent),
    Publishing(PublishingEvent),
    Composer(ComposerEvent),
    Notifications(NoticeEvent),
    Brain(BrainEvent),
    Governance(GovernanceEvent),
    Drive(DriveEvent),
    Members(super::members::MemberEvent),
    Scheduled(super::scheduled::ScheduledEvent),
    Desks(super::scheduled::desks::DesksEvent),
    Rules(RulesEvent),
    Servers(ServersEvent),
    Catalog(CatalogEvent),
    Update(UpdateEvent),
    // Why: the bound of that round of the first-sync wait has passed.
    SyncWaitElapsed(u64),
    Accounts(AccountsSnapshot),
    Sync(SyncStatus),
    // Why: `offer` is the address's discovery read as destinations, so an
    // instance that serves no harness is named before any credential;
    // `clients` is its apps section, so a build below its floor is named
    // before any credential too.
    Probed {
        address: String,
        result: ProbeResult,
        offer: DestinationsModel,
        clients: DiscoveryClients,
    },
    // Why: the share of the update downloaded so far, in whole percent.
    FloorUpdateProgress(u8),
    // Why: the installer has the update and the app must quit, or why the
    // update stopped.
    FloorUpdated(Result<(), Arc<UpdateError>>),
    SignInEnded(SignInOutcome),
    Trusted(Result<(), LiveError>),
    Discovered(DestinationsModel),
    // Why: the manifest's extension list for this host, as the sync applied
    // it; `None` while no manifest states one.
    Enabled(Option<Vec<String>>),
    Sessions(Result<Listed, LiveError>),
    // Why: the folder dialog's answer: a folder, `None` when the person
    // closed it, or why no dialog could show.
    ProjectChosen(Result<Option<PathBuf>, LiveError>),
    Loaded {
        id: SessionId,
        result: Result<Loaded, LiveError>,
    },
    Changes(Vec<Change>),
    Engine(Vec<EngineEvent>),
    // Why: a feed fell behind and dropped items; what is open is read again.
    Lagged,
    Models(Vec<ModelSpec>),
    Started(Result<Session, LiveError>),
    Sent {
        id: SessionId,
        result: Result<(), LiveError>,
    },
    Replied {
        call: String,
        accepted: bool,
    },
    Answered {
        call: String,
        accepted: bool,
    },
    Compacted {
        id: SessionId,
        result: Result<(), LiveError>,
    },
    // Why: `Ok(false)` when the store held no such session.
    Deleted {
        id: SessionId,
        result: Result<bool, LiveError>,
    },
    SignedOut(Result<(), LiveError>),
    PrefsSaved(Result<(), LiveError>),
    ToastsDue,
    CopiedElapsed(String),
    ThinkingTicked,
    // Why: why the log folder did not open, if it did not.
    LogsRevealed(Result<(), LiveError>),
    Kept(super::artifact::kept::KeptNews),
}
