//! The desktop host's frame state: core's frame, title bar, sidebar and
//! header models with the sync line and the active instance, and the reducer
//! that applies a [`FrameIntent`] to them as the harness would. The views
//! only draw it; every press comes back here through [`apply`].

pub mod seed;
#[cfg(test)]
mod tests;
mod view;

use std::cell::Cell;

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::frame::{FrameModel, MainArea, TitleBarModel};
use systemprompt_harness::client::screen::governance::{InstanceName, SyncLine};
use systemprompt_harness::client::screen::session_header::{HeaderState, SessionHeader};
use systemprompt_harness::client::screen::sidebar::{
    DayBucket, SessionEntry, SidebarModel, SidebarRow,
};
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme, current};
use systemprompt_ui_views::frame::FrameIntent;

pub use view::view;

/// One session the open project holds: its sidebar entry, its parent when it
/// is a subagent's, the day it falls in and the header it opens with.
#[derive(Debug, Clone)]
pub struct Known {
    pub entry: SessionEntry,
    pub parent: Option<SessionId>,
    pub day: DayBucket,
    pub header: SessionHeader,
}

/// The frame's state. `brand` is the tour cell's brand; a window leaves it
/// unset and draws with the installed theme. `compact` is a phone-narrow
/// window, where an open session takes the width the sidebar had.
#[derive(Debug, Clone)]
pub struct FrameApp {
    pub brand: Option<Embedded>,
    pub frame: FrameModel<()>,
    pub titlebar: TitleBarModel,
    pub sidebar: SidebarModel,
    pub header: HeaderState,
    pub sync: SyncLine,
    pub instance: Option<InstanceName>,
    pub sessions: Vec<Known>,
    pub switcher_open: bool,
    pub compact: bool,
}

/// What a tour cell tells the seed: its brand and whether it is compact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TourCell {
    pub brand: Embedded,
    pub compact: bool,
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

    pub fn current(&self) -> Option<&SessionId> {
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

    fn refresh(&mut self) {
        if matches!(self.sidebar, SidebarModel::Rows(_)) {
            self.sidebar = self.rows();
        }
    }

    fn set_open(&mut self, open: bool) {
        self.frame.sidebar_open = open;
        self.titlebar.sidebar_open = open;
    }
}

pub fn apply(app: &mut FrameApp, intent: FrameIntent) {
    match intent {
        FrameIntent::ToggleSidebar => app.set_open(!app.frame.sidebar_open),
        FrameIntent::OpenProjectSwitcher => app.switcher_open = true,
        // Why: the instance page is the settings group's; the frame has
        // nothing of its own to change.
        FrameIntent::OpenInstance => {},
        FrameIntent::FixSync(_) => app.sync = SyncLine::Syncing,
        FrameIntent::NewSession => {
            app.frame.main = MainArea::Home;
            app.refresh();
        },
        FrameIntent::ClearSearch => app.sidebar = app.rows(),
        FrameIntent::SelectSession(id) => {
            app.header = app
                .sessions
                .iter()
                .find(|k| k.entry.id == id)
                .map_or(HeaderState::Missing, |k| {
                    HeaderState::Ready(k.header.clone())
                });
            app.frame.main = MainArea::Session(id);
            // Why: on a phone-narrow window the open session replaces the
            // list, as a phone's detail does.
            if app.compact {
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

pub fn close_switcher(app: &mut FrameApp) {
    app.switcher_open = false;
}
