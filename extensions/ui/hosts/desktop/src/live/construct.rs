//! The live window's first state, built from what it starts from.

use std::collections::{BTreeMap, HashMap, HashSet};

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_engine::store::SessionId;
use systemprompt_ui_screens::build::sidebar::SessionList;
use systemprompt_ui_sections::settings::SidebarPins;
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::palette::PaletteState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::ComposerState;
use systemprompt_ui_views::docks::DockState;
use systemprompt_ui_views::pickers::PickerState;

use super::{
    Admissions, LiveApp, Page, SettingsState, Start, accounts, composer, destinations, edits, gate,
    history, members, navigation, platform_requests, prefs, publishing, scheduled, shell_extras,
    sync_wait, toasts, update, work,
};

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
            clock,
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
            thinking_tick: false,
            composer: ComposerState {
                model: None,
                draft: TextEdit::new(drafts.take(None)),
                ..ComposerState::default()
            },
            dock: DockState::default(),
            approvals: super::approvals_port::ApprovalsDesk::default(),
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
            sidebar_more: false,
            menubar: None,
            drafts,
            confirm_delete: None,
            settings: SettingsState::with_layout(prefs.scheme.into(), prefs.layout.into())
                .with_look(prefs.look.into())
                .with_chat_size(prefs.layout.chat_size())
                .with_sidebar(SidebarPins::from_saved(&prefs.sidebar.0)),
            notices: destinations::notifications::Notices::default(),
            notifications: systemprompt_ui_sections::notifications::NotificationsState::default(),
            brain: destinations::brain::BrainState::default(),
            governance: destinations::governance::GovernanceState::default(),
            drive: destinations::drive::DriveState::default(),
            members: members::MembersState::default(),
            scheduled: scheduled::ScheduledState::default(),
            scheduled_source: scheduled::ScheduledSource::default(),
            desks: scheduled::desks::ScheduledDesks::default(),
            palette: PaletteState::default(),
            recent_projects: prefs.recent_projects,
            work,
            account_menu: false,
            status_preview: None,
            session_menu: None,
            toasts: toasts::Toasts::default(),
            composing: composer::Composing::default(),
            edits: edits::Edits::default(),
            publishing: publishing::Published::default(),
            history: history::RouteHistory::default(),
            update: update::UpdateState::new(update, prefs.update),
            platform: platform_requests::PlatformState::default(),
            locale,
            instances: accounts::InstancesDesk::default(),
            remote: super::remote::RemoteDesk::default(),
            shell_extras: shell_extras::ShellExtras::default(),
            kept: super::artifact::kept::KeptHost::default(),
            chat_tokens: super::layout::ChatTokens::default(),
            glass: crate::platform::glass(),
            clock,
            outbox: Vec::new(),
            accounts: AccountsSnapshot::default(),
        };
        app.drive.ui.workspace.restore(prefs.drive_panes);
        app.on_accounts(accounts);
        app.spread_locale();
        app
    }
}
