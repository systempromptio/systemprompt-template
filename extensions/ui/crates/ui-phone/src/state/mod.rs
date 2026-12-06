//! [`PhoneState`]: everything the phone draws, the route stack and the
//! drawer, the text being typed, and the intents a press sent.
//!
//! A press changes what is local at once (a push, the drawer, a confirm
//! step) and queues an [`Intent`] for the client; the poll hands queued
//! intents to the live client and the client's snapshots back to the models.
//! Nothing is drawn as done before the instance says so.

mod actions;
pub mod artifact;
mod artifact_live;
mod artifact_news;
mod artifact_port;
pub use artifact::words as artifact_words;
mod brain;
mod browse;
pub mod conversation;
pub mod drive;
pub mod drive_device;
pub mod governance;
mod host;
mod intent;
pub mod overlay;
mod poll;
pub mod remote;
mod remote_join;
mod runs;
pub mod scheduled;
mod sections;
pub mod settings;
mod settings_facts;
mod settings_port;
pub mod titles;

use std::sync::Arc;

use chrono::{DateTime, Utc};
use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::{Live, TextEdit, Waker};
use systemprompt_ui_sections::approvals::ApprovalsState;
use systemprompt_ui_sections::conversation::ConversationState;
use systemprompt_ui_sections::notifications::NotificationsState;

use crate::live::Client;
use crate::model::{
    Admitted, Connection, HomeModel, PreferencesModel, RunDetailModel, RunsModel, SignInStage,
};
use crate::platform::{DevicePlatform, MemoryPlatform};
use crate::route::{RouteStack, Screen};

pub use intent::Intent;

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
    // Why: Conversation as its section holds it (the sessions, the open
    // transcript, the composer); this phone is its host.
    pub conversation: ConversationState,
    // Why: the agent the past conversations are narrowed to.
    pub history_agent: Option<String>,
    pub chat_connection: Connection,
    // Why: above 0 while the transcript is scrolled away from its newest
    // line; the scroll view sets it as it moves.
    pub(crate) away: Live<f32>,
    // Why: what the section last heard of it, so only a change is told.
    pub(crate) was_away: bool,
    // Why: text on its way to the clipboard at the next poll.
    pub(crate) copying: Option<String>,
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
    // Why: the recogniser is listening for the composer (the mic reads Stop).
    pub listening: bool,
    pub(crate) late_words: host::LateWords,
    // Why: the inbox as its section holds it; this phone is its host.
    pub notifications: NotificationsState,
    pub(crate) heard: sections::Heard,
    pub drive: systemprompt_ui_sections::drive::DriveState,
    pub(crate) drive_picking: Option<drive::Picking>,
    pub(crate) drive_typed: Option<drive::Typed>,
    pub governance: systemprompt_ui_sections::governance::GovernanceState,
    // Why: the Brain as its section holds it; this phone is its host.
    pub brain: systemprompt_ui_sections::brain::BrainState,
    pub remote: remote::PhoneRemoteState,
    // Why: the Artifacts section, and what the phone holds to serve it.
    pub artifacts: artifact::PhoneArtifacts,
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
            conversation: ConversationState {
                serves: conversation::serves(),
                ..ConversationState::default()
            },
            history_agent: None,
            chat_connection: Connection::Online,
            away: Live::new(0.0),
            was_away: false,
            copying: None,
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
            listening: false,
            late_words: host::LateWords::Kept,
            notifications: NotificationsState::default(),
            heard: sections::Heard::default(),
            drive: systemprompt_ui_sections::drive::DriveState {
                chrome: systemprompt_ui_sections::chrome::PageChrome::Host,
                ..Default::default()
            },
            drive_picking: None,
            drive_typed: None,
            governance: systemprompt_ui_sections::governance::GovernanceState::default(),
            brain: systemprompt_ui_sections::brain::BrainState {
                chrome: systemprompt_ui_sections::chrome::PageChrome::Host,
                ..Default::default()
            },
            remote: remote::PhoneRemoteState::default(),
            artifacts: artifact::PhoneArtifacts::default(),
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
        state.restore_titles();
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
        state.restore_titles();
        state
    }

    // Why: the state an `crate::entry::spec` starts with before a host hands it
    // a real one: offline, phone sized, with a device in memory.
    #[must_use]
    pub fn placeholder() -> Self {
        Self::offline(crate::entry::SIZE, Arc::new(MemoryPlatform::new(false)))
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
