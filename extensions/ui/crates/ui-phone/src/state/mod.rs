//! [`PhoneState`]: everything the phone draws, the route stack and the
//! drawer, the text being typed, and the intents a press sent.
//!
//! A press changes what is local at once (a push, the drawer, a confirm
//! step) and queues an [`Intent`] for the client; the poll hands queued
//! intents to the live client and the client's snapshots back to the models.
//! Nothing is drawn as done before the instance says so.

mod actions;
mod browse;
pub mod governance;
mod host;
pub mod knowledge;
pub mod library;
pub mod overlay;
mod poll;
pub mod remote;
mod remote_join;
mod runs;
pub mod scheduled;
mod sections;
pub mod sessions;
pub mod settings;
mod settings_facts;
mod settings_port;

use std::sync::Arc;

use chrono::{DateTime, Utc};
use systemprompt_identifiers::{CallId, ContextId};
use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::{Live, TextEdit, Waker};
use systemprompt_ui_sections::approvals::{ApprovalsState, Verdict};
use systemprompt_ui_sections::notifications::NotificationsState;

use crate::live::Client;
use crate::model::{
    Admitted, ChatModel, Connection, DocumentModel, DocumentsModel, HomeModel, PreferencesModel,
    RunDetailModel, RunsModel, SessionRow, SignInStage,
};
use crate::platform::{DevicePlatform, MemoryPlatform};
use crate::route::{RouteStack, Screen};

/// What a press asks the client to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    SubmitAddress(String),
    ChooseBrowser,
    ChoosePairing,
    PairingCode(String),
    BrowserReturned(String),
    SignInBack,
    TrustKey,
    Refresh(Screen),
    OpenApproval(CallId),
    CloseApproval,
    Decide {
        id: CallId,
        verdict: Verdict,
        reason: Option<String>,
    },
    OpenRun(ContextId),
    CloseRun,
    CancelRun,
    SteerRun(String),
    MoreRuns,
    FilterRuns(crate::model::RunScope),
    StartRun {
        agent: String,
        prompt: String,
        repository: Option<(String, String)>,
    },
    Schedule(crate::live::scheduled::ScheduleCall),
    StartChat(String),
    OpenChat(ContextId),
    ChatSend(String),
    ChatStop,
    ChatRetry,
    MarkRead(String),
    MarkAllRead,
    MoreInbox,
    RevokePush,
    OpenDocument(String),
    Comment(String),
    SetTheme(crate::model::ThemeWord),
    SetNotifications(bool),
    PushToken(String),
    SignOut,
    SyncNow,
    OpenFolder(Option<String>),
    MoreDocuments,
    ResolveComment(String),
    ReopenComment(String),
    FilterHistory(Option<String>),
    MoreHistory,
    Library(library::LibraryIntent),
    Knowledge(knowledge::PhoneKnowledgeIntent),
    Governance(governance::GovernanceCall),
}

/// The phone's whole state.
pub struct PhoneState {
    pub viewport: (f32, f32),
    pub now: DateTime<Utc>,
    pub fixed_clock: bool,
    pub dark: Option<bool>,
    pub reduced_motion: bool,
    pub routes: RouteStack,
    pub drawer: DrawerState,
    // Why: the toasts and the open sheet's pull (`view::overlay`).
    pub overlay: overlay::OverlayState,
    pub admitted: Admitted,
    pub user: Option<String>,
    pub instance: Option<String>,
    pub connection: Connection,
    pub signin: SignInStage,
    pub address: TextEdit,
    pub pairing: TextEdit,
    pub camera: crate::model::Camera,
    pub push_permission: Option<crate::platform::PushPermission>,
    pub home: HomeModel,
    pub sessions: Vec<SessionRow>,
    // Why: the drawer's session search.
    pub search: TextEdit,
    pub history: crate::model::HistoryModel,
    // Why: Approvals as its section holds it; this phone is its host.
    pub approvals: ApprovalsState,
    pub runs: RunsModel,
    pub run: RunDetailModel,
    pub steer: TextEdit,
    pub confirm_cancel: bool,
    pub start_draft: crate::model::StartDraft,
    // Why: the Scheduled section, and what the phone holds to serve it.
    pub scheduled: systemprompt_ui_sections::scheduled::ScheduledState,
    pub(crate) scheduled_source: scheduled::ScheduledSource,
    pub chat: ChatModel,
    pub composer: TextEdit,
    // Why: the recogniser is listening for the composer (the mic reads Stop).
    pub listening: bool,
    pub(crate) late_words: host::LateWords,
    // Why: the inbox as its section holds it; this phone is its host.
    pub notifications: NotificationsState,
    pub(crate) heard: sections::Heard,
    pub governance: systemprompt_ui_sections::governance::GovernanceState,
    pub documents: DocumentsModel,
    // Why: the folders opened from the top (id, name), the last one shown.
    pub folders: Vec<(String, String)>,
    pub document: DocumentModel,
    pub library: library::LibraryState,
    pub knowledge: knowledge::PhoneKnowledgeState,
    pub remote: remote::PhoneRemoteState,
    pub comment: TextEdit,
    pub preferences: PreferencesModel,
    pub settings: settings::PhoneSettings,
    // Why: intents not yet handed to the client.
    pub outbox: Vec<Intent>,
    // Why: every intent sent, kept when no client is attached, for tests.
    pub sent: Vec<Intent>,
    pub announcements: Vec<String>,
    // Why: the last call that failed outside any screen's own state, shown once.
    pub notice: Option<String>,
    // Why: the keyboard's last animation as the host reported it: its duration
    // in seconds and its UIKit curve. None until the host reports one.
    pub keyboard_motion: Option<(f32, u32)>,
    // Why: 1 while the page's content is scrolled under the header, else 0; the
    // scroll view sets it as it moves (`view::scrolled_under`).
    pub scrolled: Live<f32>,
    // Why: the language every view is drawn in.
    pub locale: Locale,
    platform: Arc<dyn DevicePlatform>,
    client: Option<Client>,
    remote_join: Option<crate::live::RemoteJoin>,
}

impl PhoneState {
    // Why: A phone with no client: it draws what it is given and records the
    // intents a press sends in `Self::sent`.
    #[must_use]
    pub fn offline(viewport: (f32, f32), platform: Arc<dyn DevicePlatform>) -> Self {
        Self {
            viewport,
            now: Utc::now(),
            fixed_clock: false,
            dark: None,
            reduced_motion: false,
            routes: RouteStack::new(Screen::SignIn),
            drawer: DrawerState::default(),
            overlay: overlay::OverlayState::default(),
            admitted: Admitted::default(),
            user: None,
            instance: None,
            connection: Connection::Online,
            signin: SignInStage::default(),
            address: TextEdit::new(""),
            pairing: TextEdit::new(""),
            camera: crate::model::Camera::default(),
            push_permission: None,
            home: HomeModel::default(),
            sessions: Vec::new(),
            search: TextEdit::new(""),
            history: crate::model::HistoryModel::default(),
            approvals: ApprovalsState::default(),
            runs: RunsModel::default(),
            run: RunDetailModel::default(),
            steer: TextEdit::new(""),
            confirm_cancel: false,
            start_draft: crate::model::StartDraft::default(),
            // Why: the phone's bar holds each page's title and way back.
            scheduled: systemprompt_ui_sections::scheduled::ScheduledState {
                chrome: systemprompt_ui_sections::scheduled::model::PageChrome::Host,
                ..Default::default()
            },
            scheduled_source: scheduled::ScheduledSource::default(),
            chat: ChatModel::default(),
            composer: TextEdit::new(""),
            listening: false,
            late_words: host::LateWords::Kept,
            notifications: NotificationsState::default(),
            heard: sections::Heard::default(),
            governance: systemprompt_ui_sections::governance::GovernanceState::default(),
            documents: DocumentsModel::default(),
            folders: Vec::new(),
            document: DocumentModel::default(),
            library: library::LibraryState::default(),
            knowledge: knowledge::PhoneKnowledgeState::default(),
            remote: remote::PhoneRemoteState::default(),
            comment: TextEdit::new(""),
            preferences: PreferencesModel::default(),
            settings: settings::PhoneSettings::default(),
            outbox: Vec::new(),
            sent: Vec::new(),
            announcements: Vec::new(),
            notice: None,
            keyboard_motion: None,
            scrolled: Live::new(0.0),
            locale: Locale::En,
            platform,
            client: None,
            remote_join: None,
        }
    }

    // Why: A phone driven by `client`, which it starts.
    #[must_use]
    pub fn new(viewport: (f32, f32), client: Client) -> Self {
        let mut state = Self::offline(viewport, client.platform()).with_remote(client.remote());
        client.start();
        state.signin = SignInStage::Launching;
        state.client = Some(client);
        state.restore_look();
        state
    }

    // Why: a phone made again around a `client` already started (the activity
    // recreated in the same process): starting it twice would open a second
    // sign-in, so its surfaces' current states are replayed instead.
    #[must_use]
    pub fn resume(viewport: (f32, f32), client: Client) -> Self {
        let mut state = Self::offline(viewport, client.platform()).with_remote(client.remote());
        client.replay();
        state.signin = SignInStage::Launching;
        state.client = Some(client);
        state.restore_look();
        state
    }

    // Why: the state an `crate::entry::spec` starts with before a host hands it
    // a real one: offline, phone sized, with a device in memory.
    #[must_use]
    pub fn placeholder() -> Self {
        Self::offline(crate::entry::SIZE, Arc::new(MemoryPlatform::default()))
    }

    // Why: fixes the clock the views read (tests, pictures).
    #[must_use]
    pub const fn at(mut self, now: DateTime<Utc>) -> Self {
        self.now = now;
        self.fixed_clock = true;
        self
    }

    pub const fn set_viewport(&mut self, viewport: (f32, f32)) {
        self.viewport = viewport;
    }

    #[must_use]
    pub fn platform(&self) -> &Arc<dyn DevicePlatform> {
        &self.platform
    }

    #[must_use]
    pub const fn client(&self) -> Option<&Client> {
        self.client.as_ref()
    }

    #[expect(clippy::needless_pass_by_ref_mut, reason = "a Rune view signature")]
    pub(crate) fn attach_waker(&mut self, waker: Waker) {
        if let Some(join) = &self.remote_join {
            join.set_waker(Arc::clone(&waker));
        }
        if let Some(client) = &self.client {
            client.set_waker(waker);
        }
    }

    pub fn send(&mut self, intent: Intent) {
        self.outbox.push(intent);
    }
}
