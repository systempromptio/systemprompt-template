//! The window frame drawn from core's screen models:
//!
//! the one toolbar row (which carries the session header and the two side
//! toggles), the sidebar of sessions and destinations, the working pane, and
//! the frame that lays them out as three columns at Regular and Wide.
//!
//! Each part is a pure function from tokens, a core model and a size class to
//! an element. A press or a key never changes state here: it hands the host a
//! [`FrameIntent`] through the [`Dispatch`] function the host passes in, and
//! the host maps it to a harness action. `commands` is the one table of
//! every intent with its keybinding or palette entry. The working pane's
//! own intents are [`work::WorkIntent`]s; [`FrameIntent::Work`] carries one
//! wherever a frame control, chord or palette entry raises it.

mod account_menu;
mod app_menu;
mod app_menu_tree;
mod badge;
mod changes;
mod chords;
#[cfg(test)]
mod chords_tests;
mod commands;
mod destination_keys;
mod details;
mod diff_page;
mod drawer;
mod edit_strings;
mod header;
mod header_extras;
mod intent_ids;
mod layers;
mod layers_view;
mod layout;
#[cfg(test)]
mod locale_tests;
mod menubar;
mod menubar_items;
mod menubar_view;
mod nav_strings;
mod open_sessions;
mod reading;
mod rename;
mod revert;
mod session_menu;
mod sidebar;
mod status;
mod status_bar;
mod status_flyout;
pub mod status_pill;
pub(crate) mod strings;
mod titlebar;
mod titlebar_controls;
mod titlebar_zones;
mod update;
pub(crate) mod update_strings;
mod whats_new;
mod window;
pub mod work;

pub use sidebar::channel;

pub use account_menu::{AccountMenu, MenuAccess};
pub use app_menu::AppMenu;
pub use changes::{ChangedFile, details_panel_with};
pub use chords::{frame_key, frame_key_with, page_key};
pub use commands::{FrameCommand, frame_commands, palette_entries, palette_entries_in};
pub use destination_keys::{
    DestinationKey, destination_entries, destination_entries_in, destination_keys,
};
pub use details::{DETAILS_SHEET, DetailFacts, details_panel};
pub use diff_page::{DiffHost, DiffPage, DiffRow, MAX_LINES, diff_page};
pub use drawer::DrawerAccess;
pub use header::{HeaderParts, session_header};
pub use header_extras::{HeaderExtras, session_header_with};
pub use layers::{
    HeaderLayers, LayerTab, PANE_DETAILS, PANE_LAYER, SECTION_CHAT, SECTION_NATIVE, SETTINGS_LAYER,
};
pub use layout::{COMFORTABLE_COLUMN, FOCUSED_COLUMN, LayoutPrefs, TimelineWidth, WIDE_COLUMN};
pub use menubar::{
    History, MenuBarEntry, MenuBarItem, MenuBarMenu, MenuBarModel, MenuBarState, MenuId, Panels,
    menu_bar_model,
};
pub use menubar_view::{MenuBarAccess, WindowMenuBar};
pub use open_sessions::{Landing, OpenSessions};
pub use rename::rename_dialog_in;
pub use revert::{revert_dialog, revert_dialog_in, reverted_strip, reverted_strip_in};
pub use session_menu::{
    MenuPlace, SessionMenu, SessionMenuAccess, SessionMenuAction, delete_dialog, delete_dialog_in,
};
pub use sidebar::{
    Destination, ListExtras, MoreRows, OpenMenu, OpenSession, SidebarParts, admission_reason,
    admission_reason_in, availability_reason, availability_reason_in, projects, sidebar,
    sidebar_layered, sidebar_with,
};
pub use sidebar::{
    AccountTrouble, CHANNEL_TAG_KEY, FOOT_STATUS_KEY, FootStatus, pressable, sidebar_layered_status,
};
pub use status_bar::{UpdateBar, titlebar_updating};
pub use systemprompt_ui_components::size_class::SizeClass;
pub use titlebar::{BarExtras, TitleBarStatus, title_bar_height, titlebar, titlebar_with};
pub use update::{StatusMark, UpdateLine, UpdateView};
pub use whats_new::{WhatsNew, WhatsNewHost, whats_new_dialog_in};

pub(crate) use account_menu::account_with_menu;
pub(crate) use badge::badge;
pub(crate) use session_menu::{MenuAt, menu_trigger, session_menu_at, toggle_menu};
pub(crate) use sidebar::{destination_row, empty_line, failed_line};
pub(crate) use status::account;
pub use window::{FrameEvents, FrameParts, frame};

use systemprompt_models::session::SessionId;
use systemprompt_screens::governance::Fix;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use work::WorkIntent;

/// What a press or a key in the frame asks the host to do. `Work` is a
/// working pane or side intent raised by a frame control (the title bar's
/// toggles, the change summary), a chord or a palette entry.
#[derive(Debug, Clone, PartialEq)]
pub enum FrameIntent {
    Work(WorkIntent),
    OpenProjectSwitcher,
    OpenInstance,
    FixSync(Fix),
    NewSession,
    ClearSearch,
    SelectSession(SessionId),
    ToggleExpanded(SessionId),
    OpenPalette,
    OpenDestination(String),
    ShowStatus,
    RetrySessions,
    OpenHome,
    CloseSession(SessionId),
    NextOpenSession,
    PrevOpenSession,
    SignOut,
    CloseOtherSessions(SessionId),
    SessionAction(SessionId, SessionMenuAction),
    ConfirmDelete,
    CancelDelete,
    // Why: a changed file's diff by its path, Back from it, and one of its
    // folded unchanged runs opened.
    OpenChange(String),
    CloseChange,
    ExpandFold(usize),
    ConfirmRevert,
    CancelRevert,
    // Why: Restore on the reverted strip.
    Unrevert,
    ConfirmRename,
    CancelRename,
    // Why: back and forward through the routes the window has shown.
    GoBack,
    GoForward,
    // Why: the sessions in the list's order, and those with activity.
    PrevSession,
    NextSession,
    PrevUnseen,
    NextUnseen,
    SearchSessions,
    ReopenClosedSession,
    ToggleFullscreen,
    About,
    ExportLogs,
    Quit,
    // Why: the window's zoom stepped through the page-zoom levels or back
    // to actual size.
    ZoomIn,
    ZoomOut,
    ZoomReset,
    // Why: the desktop update: a check, the download and its cancel, the
    // restart into a ready update or Later, and the release notes.
    CheckForUpdates,
    UpdateDownload,
    UpdateCancel,
    UpdateRestart,
    UpdateLater,
    ShowReleaseNotes,
    // Why: a tab of a header layer (a Settings section, a working pane
    // destination) by its key.
    SelectLayer(String),
}

// Why: one metrics source: the size class's density (a pointer's 28 to
// 32 pt rows and controls on a desktop window, the 44 pt touch minimum at
// Compact whatever the brand declares).
pub(crate) const fn hit_target(t: &Tokens, size: SizeClass) -> f32 {
    size.rows(t).hit
}

pub(crate) const fn row_height(t: &Tokens, size: SizeClass) -> f32 {
    size.rows(t).row
}

// Why: a frame control's tooltip: its name and, where the command table
// binds one, its keys.
pub(crate) fn tip(el: El, name: &str, intent: &FrameIntent) -> El {
    let keys = commands::command(intent.command_id()).and_then(|c| c.keybind);
    crate::look::tip(el, name, keys)
}

/// Which of the frame's optional controls the host wires.
///
/// A control left out is not drawn, takes no space, is not a tab stop, and
/// neither its chord nor its palette entry reaches the host. Read from a
/// [`TitleBarStatus`] with [`TitleBarStatus::offers`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag per optional control, each independent"
)]
pub struct FrameOffers {
    pub project_switcher: bool,
    pub palette: bool,
    pub instance: bool,
    pub status: bool,
    pub pane: bool,
    pub key_review: bool,
}

impl FrameOffers {
    pub const ALL: Self = Self {
        project_switcher: true,
        palette: true,
        instance: true,
        status: true,
        pane: true,
        key_review: true,
    };

    // Why: whether an intent's control is wired, so a left-out control's
    // chord and palette entry go with it.
    #[must_use]
    pub const fn admits(&self, intent: &FrameIntent) -> bool {
        match intent {
            FrameIntent::OpenProjectSwitcher => self.project_switcher,
            FrameIntent::OpenPalette => self.palette,
            FrameIntent::OpenInstance => self.instance,
            FrameIntent::Work(WorkIntent::TogglePane) => self.pane,
            FrameIntent::FixSync(Fix::ReviewKey) => self.status && self.key_review,
            FrameIntent::ShowStatus | FrameIntent::FixSync(_) => self.status,
            _ => true,
        }
    }
}

impl Default for FrameOffers {
    fn default() -> Self {
        Self::ALL
    }
}

/// How a view hands an intent to the host's state. A plain function so a
/// press handler can hold it without borrowing the view's inputs.
pub type Dispatch<S> = fn(&mut S, FrameIntent);
