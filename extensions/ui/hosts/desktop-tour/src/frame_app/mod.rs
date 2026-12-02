//! The desktop host's frame state:
//!
//! core's frame, title bar, sidebar and header models with the sync line and
//! the active instance, and the reducer that applies a [`FrameIntent`] to them
//! as the harness would, with the working pane's state beside it.
//!
//! The views only draw it; every press comes back here through [`apply`].

pub mod fixtures;
pub mod history;
mod open;
pub mod seed;
pub mod seed_dock;
pub mod seed_list;
pub mod seed_sync;
pub mod seed_talk;
pub mod seed_work;
pub mod session;
pub mod talks;
#[cfg(test)]
mod tests;
mod view;
pub mod work;
#[cfg(test)]
mod work_tests;
mod work_view;

use std::cell::Cell;

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::frame::{FrameModel, MainArea, TitleBarModel};
use systemprompt_harness::client::screen::governance::{InstanceName, SyncLine};
use systemprompt_harness::client::screen::session_header::{HeaderState, SessionHeader};
use systemprompt_harness::client::screen::sidebar::{
    DayBucket, SessionEntry, SidebarModel, SidebarRow,
};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme, current};
use systemprompt_ui_views::frame::work::{Side, WorkIntent, WorkSubject};
use systemprompt_ui_views::frame::{FrameIntent, OpenSessions, SizeClass};

pub use session::Conversation;
pub use view::view;
pub use work::Work;

/// One session the open project holds: its sidebar entry, its parent when it
/// is a subagent's, the day it falls in and the header it opens with.
#[derive(Debug, Clone)]
pub struct Known {
    pub entry: SessionEntry,
    pub parent: Option<SessionId>,
    pub day: DayBucket,
    pub header: SessionHeader,
}

/// The frame's state.
///
/// `brand`, `size` and `width` come from the tour cell; a window leaves them
/// unset and draws with the installed theme at the width it is given. On a
/// compact window the sidebar is the `drawer`. `open` is the open sessions in
/// the order the sidebar lists them, and `work` the two sides and the working
/// pane. `talk` is the open session's conversation, or the home page's
/// composer. `list_failed` is why the session list did not load, when it did
/// not. `app_menu` is whether the header row's app menu is open.
#[derive(Debug, Clone)]
pub struct FrameApp {
    pub brand: Option<Embedded>,
    pub frame: FrameModel<()>,
    pub titlebar: TitleBarModel,
    pub sidebar: SidebarModel,
    pub list_failed: Option<String>,
    pub header: HeaderState,
    pub sync: SyncLine,
    pub instance: Option<InstanceName>,
    pub sessions: Vec<Known>,
    pub size: Option<SizeClass>,
    pub width: Option<f32>,
    pub drawer: DrawerState,
    pub opened: OpenSessions,
    pub work: Work,
    pub search: TextEdit,
    pub destination: Option<String>,
    pub approvals: Option<u64>,
    pub inbox: Option<u64>,
    pub talk: Conversation,
    pub app_menu: bool,
}

/// What a tour cell tells the seed: its brand and width; the size class
/// follows from the width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TourCell {
    pub brand: Embedded,
    pub width: f32,
}

thread_local! {
    // Why: a script's seed is a plain function with no cell, so the tour
    // names the cell it is capturing here, for the seed to read.
    static TOUR_CELL: Cell<Option<TourCell>> = const { Cell::new(None) };
}

pub fn with_cell<R>(cell: TourCell, f: impl FnOnce() -> R) -> R {
    TOUR_CELL.with(|c| c.set(Some(cell)));
    let out = f();
    TOUR_CELL.with(|c| c.set(None));
    out
}

fn tour_cell() -> Option<TourCell> {
    TOUR_CELL.with(Cell::get)
}

impl FrameApp {
    pub fn tokens(&self, dark: bool) -> &'static Tokens {
        self.brand
            .map_or_else(current, UiTheme::embedded)
            .tokens(dark)
    }

    pub fn id(&self, i: usize) -> SessionId {
        self.sessions[i].entry.id.clone()
    }

    pub const fn current(&self) -> Option<&SessionId> {
        match &self.frame.main {
            MainArea::Session(id) => Some(id),
            _ => None,
        }
    }

    // Why: the rows are what core's sidebar model lists: day headers in
    // order, a subagent's session under its parent only while it is expanded.
    pub fn rows(&self) -> SidebarModel {
        let open = self.current().cloned();
        let shown = |k: &&Known| {
            k.parent.as_ref().is_none_or(|p| {
                self.sessions
                    .iter()
                    .any(|s| &s.entry.id == p && s.entry.expanded)
            })
        };
        let mut rows = Vec::new();
        let mut day = None;
        for known in self.sessions.iter().filter(shown) {
            if day != Some(known.day) {
                day = Some(known.day);
                rows.push(SidebarRow::Header(known.day));
            }
            let mut entry = known.entry.clone();
            entry.selected = open.as_ref() == Some(&entry.id);
            rows.push(SidebarRow::Session(entry));
        }
        SidebarModel::Rows(rows)
    }

    pub(crate) fn refresh(&mut self) {
        if matches!(self.sidebar, SidebarModel::Rows(_)) {
            self.sidebar = self.rows();
        }
    }

    pub fn compact(&self) -> bool {
        self.size.is_some_and(SizeClass::is_compact)
    }

    // Why: at Compact the sidebar is the drawer, which Escape and its scrim
    // close on their own, so its state is the truth there.
    #[must_use]
    pub fn sidebar_shown(&self) -> bool {
        if self.compact() {
            self.drawer.is_open()
        } else {
            self.frame.sidebar_open
        }
    }

    const fn set_open(&mut self, open: bool) {
        self.frame.sidebar_open = open;
        self.titlebar.sidebar_open = open;
        self.work.sidebar.open = open;
        if open {
            self.work.last_opened = Side::Sidebar;
        }
        if open {
            self.drawer.open();
        } else {
            self.drawer.close();
        }
    }
}

#[expect(
    clippy::match_same_arms,
    clippy::too_many_lines,
    reason = "the arms name distinct cases that agree today; one element tree or match, read top to bottom"
)]
pub fn apply(app: &mut FrameApp, intent: FrameIntent) {
    match intent {
        FrameIntent::Work(intent) => work::apply_w(app, intent),
        FrameIntent::OpenDestination(id) => {
            if let Some(view) = work::destination_view(&id) {
                work::apply_w(app, WorkIntent::Open(WorkSubject::Destination(view)));
            }
            app.destination = Some(id);
        },
        FrameIntent::OpenHome => open::home(app),
        FrameIntent::CloseSession(id) => {
            let current = app.current().cloned();
            let landing = app.opened.close(&id, current.as_ref());
            open::land(app, landing);
        },
        FrameIntent::CloseOtherSessions(id) => {
            let landing = app.opened.close_others(&id);
            open::land(app, landing);
        },
        FrameIntent::NextOpenSession => {
            let landing = app.opened.step(app.current(), true);
            open::land(app, landing);
        },
        FrameIntent::PrevOpenSession => {
            let landing = app.opened.step(app.current(), false);
            open::land(app, landing);
        },
        // Why: the switcher, the instance page and the palette are other
        // groups' screens; the frame has nothing of its own to change.
        FrameIntent::OpenProjectSwitcher
        | FrameIntent::OpenInstance
        | FrameIntent::OpenPalette
        | FrameIntent::ShowStatus
        | FrameIntent::SignOut
        | FrameIntent::SessionAction(..)
        | FrameIntent::ConfirmDelete
        | FrameIntent::CancelDelete
        | FrameIntent::OpenChange(_)
        | FrameIntent::CloseChange
        | FrameIntent::ExpandFold(_)
        | FrameIntent::ConfirmRevert
        | FrameIntent::CancelRevert
        | FrameIntent::Unrevert
        | FrameIntent::ConfirmRename
        | FrameIntent::CancelRename
        | FrameIntent::GoBack
        | FrameIntent::GoForward
        | FrameIntent::PrevSession
        | FrameIntent::NextSession
        | FrameIntent::PrevUnseen
        | FrameIntent::NextUnseen
        | FrameIntent::SearchSessions
        | FrameIntent::ReopenClosedSession
        | FrameIntent::ToggleFullscreen
        | FrameIntent::About
        | FrameIntent::ExportLogs
        | FrameIntent::Quit
        | FrameIntent::ZoomIn
        | FrameIntent::ZoomOut
        | FrameIntent::ZoomReset
        | FrameIntent::CheckForUpdates
        | FrameIntent::UpdateDownload
        | FrameIntent::UpdateCancel
        | FrameIntent::UpdateRestart
        | FrameIntent::UpdateLater
        | FrameIntent::ShowReleaseNotes => {},
        FrameIntent::SelectLayer(key) => work_view::select(app, &key),
        FrameIntent::FixSync(_) => app.sync = SyncLine::Syncing,
        FrameIntent::NewSession => open::home(app),
        FrameIntent::ClearSearch => app.sidebar = app.rows(),
        FrameIntent::RetrySessions => {
            app.list_failed = None;
            app.sidebar = app.rows();
        },
        FrameIntent::SelectSession(id) => {
            app.header = app
                .sessions
                .iter()
                .find(|k| k.entry.id == id)
                .map_or(HeaderState::Missing, |k| {
                    HeaderState::Ready(k.header.clone())
                });
            app.talk = Conversation {
                transcript: talks::ready(),
                ..Conversation::default()
            };
            app.opened.select(&id);
            app.frame.main = MainArea::Session(id);
            // Why: on a phone-narrow window the open session replaces the
            // list, as a phone's detail does.
            if app.compact() {
                app.set_open(false);
            }
            app.refresh();
        },
        FrameIntent::ToggleExpanded(id) => {
            if let Some(k) = app.sessions.iter_mut().find(|k| k.entry.id == id) {
                k.entry.expanded = !k.entry.expanded;
            }
            app.refresh();
        },
    }
}
