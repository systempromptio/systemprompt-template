//! The live app: the desktop host's default run mode, against a real
//! instance. The sign-in gate until an account is signed in, then the
//! project's sessions in the sidebar, the open session's transcript kept
//! current as the reply streams in, the composer, the approval dock and the
//! model picker and the question dock. Links into the app (`links`) open
//! a project, a new or saved session, or the sign-in at an address.
//! Settings (`settings`) is a working destination. Destinations this host
//! does not drive live (Drive, Governance) are absent
//! rather than drawn from fixtures, except that one the instance does not
//! admit is listed disabled with its reason.
//!
//! The state is plain data with a reducer: a press calls an intent handler
//! (`intents`, `gate`), a result from the tokio side arrives as an
//! [`Event`] (`reduce`), and anything that needs the services is queued as
//! an [`Effect`] that `runner` carries out. Nothing here needs a window or
//! a runtime, so the reducer is tested on its own.

pub mod account;
pub mod approvals;
pub mod attachments;
pub mod clipboard;
pub mod composer;
pub mod destinations;
pub mod drafts;
pub mod drive;
pub mod effect;
pub mod extension_prefs;
pub mod extension_services;
pub mod feeds;
pub mod follow;
pub mod gate;
pub mod inspector;
pub mod intents;
pub mod key_trust;
pub mod launch;
pub mod links;
pub mod navigation;
pub mod offers;
pub mod listing;
pub mod open;
pub mod palette;
pub mod paths;
pub mod prefs;
pub mod projects;
pub mod questions;
pub mod reduce;
pub mod rules;
pub mod runner;
pub mod services;
pub mod session_menu;
pub mod settings;
pub mod settings_agents;
pub mod settings_intents;
pub mod settings_servers;
pub mod shell;
pub mod stream;
pub mod sync_wait;
pub mod tabs;
pub mod toasts;
#[cfg(test)]
mod tests;
pub mod tour;
pub mod tour_reading;
pub mod view;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::view::SyncStatus;
use systemprompt_engine::run::{ModelSpec, RunStatus};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::sidebar::SessionList;
use systemprompt_harness::client::screen::window_restore::WindowRestore;
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::palette::PaletteState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::ComposerState;
use systemprompt_ui_views::docks::DockState;
use systemprompt_ui_views::pickers::PickerState;
use systemprompt_ui_views::transcript::TranscriptState;

pub use destinations::Admissions;
pub use drafts::Drafts;
pub use effect::{Effect, Event};
pub use gate::Gate;
pub use links::open_link;
pub use open::OpenSession;
pub use prefs::Prefs;
pub use session_menu::SessionAction;
pub use settings::SettingsState;
pub use tabs::Page;

/// What the window starts from: the accounts as saved, the project the
/// sessions belong to (none until the person chooses a folder), the saved
/// window, the drafts left unsent and the brand's default instance (none on a
/// release channel, where the gate asks for the address).
#[derive(Debug, Clone, Default)]
pub struct Start {
    pub accounts: AccountsSnapshot,
    pub project: Option<PathBuf>,
    pub prefs: Prefs,
    pub drafts: Drafts,
    pub default_instance: Option<String>,
}

pub struct LiveApp {
    pub gate: Option<Gate>,
    pub address: TextEdit,
    pub default_instance: Option<String>,
    pub admissions: Admissions,
    pub accounts: AccountsSnapshot,
    pub sync: Option<SyncStatus>,
    // Why: the bounded wait for the first applied sync after sign-in.
    pub sync_wait: sync_wait::SyncWait,
    // Why: no folder stands in for a project the person has not chosen: the
    // engine reads the whole of the directory a session opens in (NF-37).
    pub project: Option<PathBuf>,
    pub sessions: SessionList,
    pub listing: bool,
    // Why: why the session list did not load, drawn in its place with Retry.
    pub list_failed: Option<String>,
    pub expanded: HashSet<SessionId>,
    pub statuses: HashMap<SessionId, RunStatus>,
    pub open: Option<OpenSession>,
    pub transcript: TranscriptState,
    pub composer: ComposerState,
    pub dock: DockState,
    // Why: the calls in the dock (approvals and questions), and those this
    // window answered and awaits the engine's word on.
    pub docked: HashSet<String>,
    pub answering: HashSet<String>,
    pub picker: PickerState,
    pub models: Vec<ModelSpec>,
    pub models_loaded: bool,
    pub model: Option<String>,
    pub recent_models: Vec<String>,
    pub drawer: DrawerState,
    pub inspector_drawer: DrawerState,
    pub search: TextEdit,
    pub window: WindowRestore,
    pub trusting: bool,
    // Why: the signed-in work (the list, the models) has started.
    pub live: bool,
    // Why: the session the last window had open, selected once the list
    // that holds it arrives.
    pub restore: Option<SessionId>,
    // Why: the open tabs in the strip's order, the page under the strip,
    // and whether the app menu is open.
    pub tabs: Vec<SessionId>,
    pub page: Page,
    pub app_menu: bool,
    // Why: the unsent drafts of every session but the open one, whose draft
    // is the composer's.
    pub drafts: Drafts,
    // Why: the session a delete waits on the person's confirmation for.
    pub confirm_delete: Option<SessionId>,
    // Why: the Settings destination's own state (its section, the scheme,
    // each control's save).
    pub settings: SettingsState,
    // Why: the notifications inbox, the one extension destination wired.
    pub notices: destinations::notifications::Notices,
    // Why: the Brain's facts, review queue and open fact.
    pub brain: destinations::brain::BrainState,
    // Why: the open session's rules in force and the governor's decisions.
    pub governance: destinations::governance::GovernanceState,
    // Why: the Drive's browse, open document and sync status.
    pub drive: destinations::drive::DriveState,
    // Why: the command palette, and the folders opened lately (most recent
    // first) that the project switcher lists.
    pub palette: PaletteState,
    pub recent_projects: Vec<PathBuf>,
    // Why: the details panel (saved), the account menu and the toasts.
    pub inspector: bool,
    pub account_menu: bool,
    // Why: the key of the session menu that is open (a row's, the
    // header's or a tab's), one at a time.
    pub session_menu: Option<String>,
    pub toasts: toasts::Toasts,
    // Why: the composer's lists, the drag over the window, waiting files.
    pub composing: composer::Composing,
    outbox: Vec<Effect>,
}

impl LiveApp {
    #[must_use]
    pub fn new(start: Start) -> Self {
        let Start {
            accounts,
            project,
            prefs,
            mut drafts,
            default_instance,
        } = start;
        let window = prefs.window.clone().unwrap_or_else(prefs::first_window);
        let restore = window.route.as_deref().and_then(|r| SessionId::parse(r).ok());
        let mut drawer = DrawerState::default();
        if window.sidebar.open {
            drawer.open();
        }
        let address = gate::first_address(&accounts);
        let tabs = prefs
            .tabs
            .iter()
            .filter_map(|id| SessionId::parse(id).ok())
            .collect();
        let mut app = Self {
            gate: None,
            address: TextEdit::new(address),
            default_instance,
            admissions: Admissions::default(),
            sync: None,
            sync_wait: sync_wait::SyncWait::default(),
            project,
            sessions: SessionList::default(),
            listing: false,
            list_failed: None,
            expanded: HashSet::new(),
            statuses: HashMap::new(),
            open: None,
            transcript: navigation::fresh_transcript(),
            composer: ComposerState {
                model: None,
                draft: TextEdit::new(drafts.take(None)),
                ..ComposerState::default()
            },
            dock: DockState::default(),
            docked: HashSet::new(),
            answering: HashSet::new(),
            picker: PickerState::default(),
            models: Vec::new(),
            models_loaded: false,
            model: prefs.model,
            recent_models: prefs.recent_models,
            drawer,
            inspector_drawer: DrawerState::default(),
            search: TextEdit::default(),
            window,
            trusting: false,
            live: false,
            restore,
            tabs,
            page: Page::default(),
            app_menu: false,
            drafts,
            confirm_delete: None,
            settings: SettingsState::new(prefs.scheme.into()),
            notices: destinations::notifications::Notices::default(),
            brain: destinations::brain::BrainState::default(),
            governance: destinations::governance::GovernanceState::default(),
            drive: destinations::drive::DriveState::default(),
            palette: PaletteState::default(),
            recent_projects: prefs.recent_projects,
            inspector: prefs.inspector,
            account_menu: false,
            session_menu: None,
            toasts: toasts::Toasts::default(),
            composing: composer::Composing::default(),
            outbox: Vec::new(),
            accounts: AccountsSnapshot::default(),
        };
        app.on_accounts(accounts);
        app
    }

    pub fn push(&mut self, effect: Effect) {
        self.outbox.push(effect);
    }

    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.outbox)
    }

    #[must_use]
    pub fn current(&self) -> Option<&SessionId> {
        self.open.as_ref().map(|open| &open.id)
    }

    #[must_use]
    pub const fn sidebar_open(&self) -> bool {
        self.window.sidebar.open
    }

    // Why: the model a send goes to, by its display name for the chip and
    // the header; the session's own model until the person picks one.
    #[must_use]
    pub fn model_name(&self) -> Option<&str> {
        let id = self.model.as_deref().or_else(|| {
            self.open
                .as_ref()
                .and_then(|o| o.session.as_ref())
                .and_then(|s| s.model.as_deref())
        })?;
        Some(
            self.models
                .iter()
                .find(|m| m.id == id)
                .map_or(id, |m| m.name.as_str()),
        )
    }
}
