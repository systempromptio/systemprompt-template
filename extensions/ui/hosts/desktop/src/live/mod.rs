//! The live app, the desktop host's default run mode against a real instance.
//!
//! The sign-in gate, the project's sessions, the open transcript, the composer,
//! the docks, the pickers and the admitted destinations; links are `links`. A
//! press calls an intent handler, a tokio result is an [`Event`] (`reduce`),
//! and work for the services is an [`Effect`] that `runner` carries out.

pub mod account;
pub mod app_commands;
pub mod approvals;
pub mod attachments;
pub mod clipboard;
pub mod composer;
pub mod destinations;
pub mod drafts;
pub mod drive;
pub mod edits;
pub mod effect;
pub mod error;
pub mod extension_prefs;
pub mod extension_services;
pub mod feeds;
pub mod follow;
pub mod frame_intents;
pub mod gate;
pub mod gate_floor;
pub mod history;
pub mod instance_down;
pub mod intents;
pub mod key_trust;
pub mod launch;
pub mod layers;
pub mod layout;
pub mod links;
pub mod listing;
pub mod look;
pub mod menubar;
pub mod motion;
pub mod navigation;
pub mod offers;
pub mod open;
pub mod palette;
pub mod paths;
pub mod platform_requests;
pub mod prefs;
pub mod projects;
pub mod publishing;
pub mod publishing_run;
pub mod questions;
pub mod reduce;
pub mod rules;
pub mod runner;
pub mod services;
pub mod session_menu;
pub mod settings;
pub mod settings_agents;
pub mod settings_intents;
pub mod settings_page;
pub mod settings_servers;
pub mod shell;
mod shell_head;
pub mod slot;
pub mod start;
pub mod stream;
pub mod sync_wait;
pub mod tabs;
#[cfg(test)]
mod tests;
pub mod toasts;
pub mod update;
pub mod view;
mod view_chrome;
pub mod work;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::view::SyncStatus;
use systemprompt_engine::run::{ModelSpec, RunStatus};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::sidebar::SessionList;
use systemprompt_harness::client::screen::window_restore::WindowRestore;
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::palette::PaletteState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::ComposerState;
use systemprompt_ui_views::docks::DockState;
use systemprompt_ui_views::frame::OpenSessions;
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
pub use start::Start;
pub use tabs::Page;

#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags a host sets one by one"
)]
pub struct LiveApp {
    pub gate: Option<Gate>,
    pub address: TextEdit,
    pub default_instance: Option<String>,
    pub admissions: Admissions,
    pub accounts: AccountsSnapshot,
    pub sync: Option<SyncStatus>,
    // Why: the bounded wait for the first applied sync after sign-in.
    pub sync_wait: sync_wait::SyncWait,
    // Why: no folder stands in for an unchosen project: the engine reads all of it (NF-37).
    pub project: Option<PathBuf>,
    pub sessions: SessionList,
    pub listing: bool,
    // Why: why the session list did not load, drawn in its place with Retry.
    pub list_failed: Option<String>,
    pub expanded: HashSet<SessionId>,
    pub statuses: HashMap<SessionId, RunStatus>,
    pub open: Option<OpenSession>,
    pub transcript: TranscriptState,
    // Why: core stamps a reply's start and end but not its first token; the
    // window notes, by message id, when it first saw one stream in.
    pub first_tokens: BTreeMap<String, i64>,
    pub composer: ComposerState,
    pub dock: DockState,
    pub picker: PickerState,
    pub models: Vec<ModelSpec>,
    pub models_loaded: bool,
    pub model: Option<String>,
    pub recent_models: Vec<String>,
    pub drawer: DrawerState,
    pub search: TextEdit,
    pub window: WindowRestore,
    pub trusting: bool,
    // Why: the signed-in work (the list, the models) has started.
    pub live: bool,
    // Why: the session the last window had open, selected once the list
    // that holds it arrives.
    pub restore: Option<SessionId>,
    // Why: the open sessions in the order Ctrl+Tab walks them (the
    // sidebar's head lists them) with those closed lately, and the page the
    // centre shows.
    pub opened: OpenSessions,
    pub page: Page,
    pub app_menu: bool,
    // Why: the key of the in-app menu bar's open menu (`file`, `view`, ...).
    pub menubar: Option<String>,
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
    // Why: the working pane beside the conversation and the two sides'
    // widths (saved), the account menu and the toasts.
    pub work: work::WorkState,
    pub account_menu: bool,
    // Why: the key of the session menu that is open (a row's, the
    // header's or a tab's), one at a time.
    pub session_menu: Option<String>,
    pub toasts: toasts::Toasts,
    // Why: the composer's lists, the drag over the window, waiting files.
    pub composing: composer::Composing,
    pub edits: edits::Edits,
    // Why: the open and running sessions this device publishes.
    pub publishing: publishing::Published,
    // Why: the routes behind and ahead for Go back and Go forward.
    pub history: history::RouteHistory,
    // Why: the desktop update, its flyout and What's New.
    pub update: update::UpdateState,
    pub platform: platform_requests::PlatformState,
    // Why: the language every view is drawn in, saved in the window file.
    pub locale: Locale,
    outbox: Vec<Effect>,
}

impl LiveApp {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "one element tree or match, read top to bottom"
    )]
    pub fn new(start: Start) -> Self {
        let Start {
            accounts,
            project,
            prefs,
            mut drafts,
            default_instance,
            update,
        } = start;
        let locale = prefs.locale();
        let window = prefs.window.clone().unwrap_or_else(prefs::first_window);
        let work = work::WorkState::restore(&prefs);
        let restore = window
            .route
            .as_deref()
            .and_then(|r| SessionId::parse(r).ok());
        let mut drawer = DrawerState::default();
        if window.sidebar.open {
            drawer.open();
        }
        let address = gate::first_address(&accounts);
        let opened = prefs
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
            first_tokens: BTreeMap::new(),
            composer: ComposerState {
                model: None,
                draft: TextEdit::new(drafts.take(None)),
                ..ComposerState::default()
            },
            dock: DockState::default(),
            picker: PickerState::default(),
            models: Vec::new(),
            models_loaded: false,
            model: prefs.model,
            recent_models: prefs.recent_models,
            drawer,
            search: TextEdit::default(),
            window,
            trusting: false,
            live: false,
            restore,
            opened,
            page: Page::default(),
            app_menu: false,
            menubar: None,
            drafts,
            confirm_delete: None,
            settings: SettingsState::with_layout(prefs.scheme.into(), prefs.layout.into())
                .with_look(prefs.look.into()),
            notices: destinations::notifications::Notices::default(),
            brain: destinations::brain::BrainState::default(),
            governance: destinations::governance::GovernanceState::default(),
            drive: destinations::drive::DriveState::default(),
            palette: PaletteState::default(),
            recent_projects: prefs.recent_projects,
            work,
            account_menu: false,
            session_menu: None,
            toasts: toasts::Toasts::default(),
            composing: composer::Composing::default(),
            edits: edits::Edits::default(),
            publishing: publishing::Published::default(),
            history: history::RouteHistory::default(),
            update: update::UpdateState::new(update, prefs.update),
            platform: platform_requests::PlatformState::default(),
            locale,
            outbox: Vec::new(),
            accounts: AccountsSnapshot::default(),
        };
        app.on_accounts(accounts);
        app.spread_locale();
        app
    }

    pub fn push(&mut self, effect: Effect) {
        self.outbox.push(effect);
    }

    pub fn take_effects(&mut self) -> Vec<Effect> {
        self.spread_locale();
        work::follow(self);
        self.follow_publishing();
        self.sync_dock();
        self.follow_route();
        std::mem::take(&mut self.outbox)
    }
}
