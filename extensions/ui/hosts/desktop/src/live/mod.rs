//! The live app, the desktop host's default run mode against a real instance.
//!
//! The sign-in gate, the project's sessions, the open transcript, the composer,
//! the docks, the pickers and the admitted destinations; links are `links`. A
//! press calls an intent handler, a tokio result is an [`Event`] (`reduce`),
//! and work for the services is an [`Effect`] that `runner` carries out.

pub mod account;
pub mod accounts;
pub mod app_commands;
pub mod approvals;
pub mod approvals_port;
mod artifact;
pub mod attachments;
pub mod clipboard;
pub mod cloud_models;
pub mod composer;
mod construct;
pub mod destinations;
pub mod drafts;
pub mod drive;
pub mod edits;
pub mod effect;
mod effort;
pub mod error;
pub mod extension_prefs;
pub mod extension_services;
pub mod feeds;
pub mod follow;
pub mod foot_status;
pub mod frame_intents;
pub mod gate;
pub mod gate_floor;
mod held;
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
pub mod members;
pub mod menubar;
pub mod motion;
pub mod navigation;
pub mod offers;
pub mod open;
mod outbox;
pub mod palette;
mod palette_messages;
pub mod paths;
pub mod person;
pub mod platform_requests;
pub mod prefs;
pub mod product;
pub mod projects;
pub mod publishing;
pub mod publishing_run;
pub mod questions;
pub mod reduce;
pub mod remote;
pub mod rules;
pub mod runner;
mod runner_link;
mod runner_tasks;
pub mod scheduled;
pub mod services;
pub mod session_menu;
pub mod settings;
pub mod settings_agents;
pub mod settings_intents;
pub mod settings_page;
pub mod settings_servers;
pub mod shell;
pub mod shell_extras;
mod shell_head;
mod shell_reading;
pub mod slot;
pub mod start;
pub mod start_error;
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
use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::SessionId;
use systemprompt_models::session::run::ModelSpec;
use systemprompt_ui_screens::build::sidebar::SessionList;
use systemprompt_ui_screens::window_restore::WindowRestore;
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::palette::PaletteState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::ComposerState;
use systemprompt_ui_views::docks::DockState;
use systemprompt_ui_views::frame::OpenSessions;
use systemprompt_ui_views::pickers::PickerState;
use systemprompt_ui_views::transcript::TranscriptState;

pub use artifact::kept::{KeptFx, KeptNews};
pub use destinations::Admissions;
pub use drafts::Drafts;
pub use effect::{Effect, Event};
pub use gate::Gate;
pub use links::open_link;
pub use open::OpenSession;
pub use prefs::Prefs;
pub use session_menu::SessionAction;
pub use settings::SettingsState;
pub use start::{Clock, Start};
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
    // Why: a folder the person chose or the default work folder
    // (`<Documents>/systemprompt`, made at launch); never a folder the app
    // came across, which the engine would read all of.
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
    // Why: a second's wake is on its way for a streaming thought's clock.
    pub thinking_tick: bool,
    pub composer: ComposerState,
    pub dock: DockState,
    // Why: Approvals as its section holds it, served through its port.
    pub approvals: approvals_port::ApprovalsDesk,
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
    // Why: the sidebar foot's More menu, listing the destinations not pinned.
    pub sidebar_more: bool,
    // Why: the key of the in-app menu bar's open menu (`file`, `view`, ...).
    pub menubar: Option<String>,
    // Why: every session's unsent draft but the open one's (the composer's).
    pub drafts: Drafts,
    // Why: the session a delete waits on the person's confirmation for.
    pub confirm_delete: Option<SessionId>,
    // Why: Settings' own state (its section, the scheme, each save).
    pub settings: SettingsState,
    // Why: the notifications inbox, the one extension destination wired.
    pub notices: destinations::notifications::Notices,
    // Why: the inbox as the section holds it, served through its port.
    pub notifications: systemprompt_ui_sections::notifications::NotificationsState,
    // Why: the Brain's facts, review queue and open fact.
    pub brain: destinations::brain::BrainState,
    // Why: the open session's rules in force and the governor's decisions.
    pub governance: destinations::governance::GovernanceState,
    // Why: the Drive's browse, open document and sync status.
    pub drive: destinations::drive::DriveState,
    // Why: the Messages destination.
    pub members: members::MembersState,
    pub scheduled: scheduled::ScheduledState,
    pub scheduled_source: scheduled::ScheduledSource,
    pub desks: scheduled::desks::ScheduledDesks,
    // Why: the palette, and the project switcher's recent folders.
    pub palette: PaletteState,
    pub recent_projects: Vec<PathBuf>,
    // Why: the working pane beside the conversation and the two sides'
    // widths (saved), the account menu and the toasts.
    pub work: work::WorkState,
    pub account_menu: bool,
    pub status_preview: Option<usize>,
    // Why: the open session menu's key (a row's, the header's or a tab's).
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
    pub instances: accounts::InstancesDesk,
    // Why: remote control's page, its asks and the view last read.
    pub remote: remote::RemoteDesk,
    // Why: the welcome over a new session and the sidebar's projects.
    pub shell_extras: shell_extras::ShellExtras,
    // Why: kept artifacts: the chats' record, held islands and live results.
    pub(crate) kept: artifact::kept::KeptHost,
    chat_tokens: layout::ChatTokens,
    glass: bool,
    pub clock: Clock,
    outbox: Vec<Effect>,
}
