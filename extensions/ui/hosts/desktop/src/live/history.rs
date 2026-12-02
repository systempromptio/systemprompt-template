//! Back and forward through the routes the window has shown:
//!
//! Home, a session (or a new empty one), a destination, or Settings at a
//! section. [`RouteHistory`] is plain data; the live state records its route
//! after every handler and every arrival, so a route reached by any path is
//! recorded, and going back or forward moves through the list without
//! recording.

use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::settings::SettingsSection;

use super::settings::SETTINGS_ID;
use super::{LiveApp, Page, intents};

// Why: as many steps back as a browser keeps in reach without the list
// growing for the life of the window.
pub const CAP: usize = 50;

/// Where the window is: what a step back or forward returns to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Home,
    // Why: `None` is a new session, which has no id until its first send.
    Session(Option<SessionId>),
    Destination(String),
    Settings(Option<SettingsSection>),
}

/// The routes behind and ahead of the one shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouteHistory {
    back: Vec<Route>,
    forward: Vec<Route>,
    current: Option<Route>,
}

impl RouteHistory {
    // Why: a new route puts the one shown behind it and drops what was
    // ahead, as a browser does; the same route again records nothing.
    pub fn visit(&mut self, route: Route) {
        if self.current.as_ref() == Some(&route) {
            return;
        }
        if let Some(previous) = self.current.replace(route) {
            self.back.push(previous);
            if self.back.len() > CAP {
                self.back.remove(0);
            }
            self.forward.clear();
        }
    }

    // Why: the nearest route behind that `shows` admits; one that can no
    // longer be shown (a deleted session) is dropped on the way.
    pub fn back(&mut self, shows: impl Fn(&Route) -> bool) -> Option<Route> {
        while let Some(to) = self.back.pop() {
            if !shows(&to) {
                continue;
            }
            if let Some(left) = self.current.replace(to.clone()) {
                self.forward.push(left);
            }
            return Some(to);
        }
        None
    }

    pub fn forward(&mut self, shows: impl Fn(&Route) -> bool) -> Option<Route> {
        while let Some(to) = self.forward.pop() {
            if !shows(&to) {
                continue;
            }
            if let Some(left) = self.current.replace(to.clone()) {
                self.back.push(left);
            }
            return Some(to);
        }
        None
    }

    // Why: the route a step actually reached, which a page that refused
    // to open leaves different from the one asked for.
    pub fn settle(&mut self, route: Route) {
        self.current = Some(route);
    }

    #[must_use]
    pub const fn current(&self) -> Option<&Route> {
        self.current.as_ref()
    }

    #[must_use]
    pub const fn behind(&self) -> usize {
        self.back.len()
    }

    #[must_use]
    pub const fn ahead(&self) -> usize {
        self.forward.len()
    }
}

impl LiveApp {
    #[must_use]
    pub fn route(&self) -> Route {
        match &self.page {
            Page::Home => Route::Home,
            Page::Session => Route::Session(self.current().cloned()),
            Page::Destination(id) if id == SETTINGS_ID => Route::Settings(self.settings.section),
            Page::Destination(id) => Route::Destination(id.clone()),
            Page::Section(view) => Route::Destination(super::work::id_of(*view).to_owned()),
        }
    }

    pub(super) fn follow_route(&mut self) {
        let now = self.route();
        self.history.visit(now);
    }

    fn shows(&self, route: &Route) -> bool {
        match route {
            Route::Session(Some(id)) => self.sessions.contains(id) || self.opened.contains(id),
            Route::Destination(id) => self
                .destinations()
                .iter()
                .any(|d| &d.id == id && d.unavailable.is_none()),
            Route::Home | Route::Session(None) | Route::Settings(_) => true,
        }
    }

    pub(super) fn go_back(&mut self) {
        self.step_history(false);
    }

    pub(super) fn go_forward(&mut self) {
        self.step_history(true);
    }

    fn step_history(&mut self, forward: bool) {
        self.follow_route();
        let mut history = std::mem::take(&mut self.history);
        let to = if forward {
            history.forward(|r| self.shows(r))
        } else {
            history.back(|r| self.shows(r))
        };
        self.history = history;
        let Some(to) = to else {
            return;
        };
        self.show_route(to);
        let reached = self.route();
        self.history.settle(reached);
    }

    fn show_route(&mut self, route: Route) {
        match route {
            Route::Home => self.page = Page::Home,
            Route::Session(Some(id)) => self.select(id),
            Route::Session(None) => intents::frame(self, FrameIntent::NewSession),
            Route::Destination(id) => intents::frame(self, FrameIntent::OpenDestination(id)),
            Route::Settings(section) => self.open_settings(section),
        }
    }
}
