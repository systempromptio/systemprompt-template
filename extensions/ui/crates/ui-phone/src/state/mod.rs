//! [`PhoneState`]: everything the phone draws, the route stack and the
//! drawer, the text being typed, and the intents a press sent.
//!
//! A press changes what is local at once (a push, the drawer, a confirm
//! step) and queues an [`Intent`] for the client; the poll hands queued
//! intents to the live client and the client's snapshots back to the models.
//! Nothing is drawn as done before the instance says so.

mod actions;
mod browse;
mod host;
mod poll;
mod runs;
pub mod settings;

use std::sync::Arc;

use chrono::{DateTime, Utc};
use systemprompt_identifiers::{CallId, ContextId, ScheduledJobId};
use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::{Live, TextEdit, Waker};

use crate::live::Client;
use crate::model::{
    Admitted, ApprovalsModel, ChatModel, Connection, DocumentModel, DocumentsModel, HomeModel,
    InboxModel, PreferencesModel, RunDetailModel, RunsModel, SessionRow, SignInStage,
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
        allow: bool,
    },
    AllowForSession(CallId),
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
    CreateSchedule {
        name: String,
        agent: String,
        prompt: String,
        cron: String,
    },
    PauseSchedule(ScheduledJobId),
    ResumeSchedule(ScheduledJobId),
    RunScheduleNow(ScheduledJobId),
    StartChat(String),
    OpenChat(ContextId),
    ChatSend(String),
    ChatStop,
    ChatRetry,
    MarkRead(String),
    MarkAllRead,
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
    pub history: crate::model::HistoryModel,
    pub approvals: ApprovalsModel,
    pub confirm_widening: Option<CallId>,
    pub runs: RunsModel,
    pub run: RunDetailModel,
    pub steer: TextEdit,
    pub confirm_cancel: bool,
    pub start_draft: crate::model::StartDraft,
    pub schedules: crate::model::SchedulesModel,
    pub schedule_draft: crate::model::ScheduleDraft,
    pub chat: ChatModel,
    pub composer: TextEdit,
    // Why: the recogniser is listening for the composer (the mic reads Stop).
    pub listening: bool,
    pub inbox: InboxModel,
    pub documents: DocumentsModel,
    // Why: the folders opened from the top, each id with its name, the
    // last the one shown; the listing names only the folder it shows.
    pub folders: Vec<(String, String)>,
    pub document: DocumentModel,
    pub comment: TextEdit,
    pub preferences: PreferencesModel,
    pub settings: settings::SettingsPage,
    pub confirm_sign_out: bool,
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
}

impl std::fmt::Debug for PhoneState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneState")
            .field("viewport", &self.viewport)
            .field("routes", &self.routes)
            .field("admitted", &self.admitted)
            .finish_non_exhaustive()
    }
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
            history: crate::model::HistoryModel::default(),
            approvals: ApprovalsModel::default(),
            confirm_widening: None,
            runs: RunsModel::default(),
            run: RunDetailModel::default(),
            steer: TextEdit::new(""),
            confirm_cancel: false,
            start_draft: crate::model::StartDraft::default(),
            schedules: crate::model::SchedulesModel::default(),
            schedule_draft: crate::model::ScheduleDraft::default(),
            chat: ChatModel::default(),
            composer: TextEdit::new(""),
            listening: false,
            inbox: InboxModel::default(),
            documents: DocumentsModel::default(),
            folders: Vec::new(),
            document: DocumentModel::default(),
            comment: TextEdit::new(""),
            preferences: PreferencesModel::default(),
            settings: settings::SettingsPage::default(),
            confirm_sign_out: false,
            outbox: Vec::new(),
            sent: Vec::new(),
            announcements: Vec::new(),
            notice: None,
            keyboard_motion: None,
            scrolled: Live::new(0.0),
            locale: Locale::En,
            platform,
            client: None,
        }
    }

    // Why: A phone driven by `client`, which it starts.
    #[must_use]
    pub fn new(viewport: (f32, f32), client: Client) -> Self {
        let mut state = Self::offline(viewport, client.platform());
        client.start();
        state.client = Some(client);
        state
    }

    // Why: a phone made again around a `client` already started (the activity
    // recreated in the same process): starting it twice would open a second
    // sign-in, so its surfaces' current states are replayed instead.
    #[must_use]
    pub fn resume(viewport: (f32, f32), client: Client) -> Self {
        let mut state = Self::offline(viewport, client.platform());
        client.replay();
        state.client = Some(client);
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

    // Why: the keyboard's next animation as the host reports it before the
    // inset moves: `duration` in seconds and UIKit's `curve` raw value.
    // Docked bottoms then follow the keyboard on it.
    pub const fn set_keyboard_motion(&mut self, duration: f32, curve: u32) {
        let duration = if duration.is_finite() {
            duration.max(0.0)
        } else {
            0.0
        };
        self.keyboard_motion = Some((duration, curve));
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
        if let Some(client) = &self.client {
            client.set_waker(waker);
        }
    }

    pub fn send(&mut self, intent: Intent) {
        self.outbox.push(intent);
    }

    pub fn browser_returned(&mut self, redirect: String) {
        self.send(Intent::BrowserReturned(redirect));
    }

    pub fn pairing_scanned(&mut self, code: String) {
        self.pairing = TextEdit::new(code.clone());
        self.camera = crate::model::Camera::Off;
        self.send(Intent::PairingCode(code));
    }

    pub fn push_token(&mut self, token: String) {
        self.send(Intent::PushToken(token));
    }
}
