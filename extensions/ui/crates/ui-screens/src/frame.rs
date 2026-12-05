//! The window frame and title bar: what the root view shows in its main area,
//! whether the sign-in gate covers it, and what the title bar offers.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::path::PathBuf;

use systemprompt::identifiers::engine::SessionId;

/// Where the main area is. `K` is the surface's key for an extension screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route<K> {
    Session,
    Settings { page: Option<String> },
    Screen(K),
}

/// What the main area holds once the route and the current session are
/// known.
///
/// `Home` when no session is current (the home screen over the
/// composer), `Session` for the open session's transcript, docks and
/// composer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MainArea<K> {
    Home,
    Session(SessionId),
    Settings { page: Option<String> },
    Screen(K),
}

/// The root view's model.
///
/// `gated`: the sign-in gate covers everything below
/// the title bar, while no instance is signed in (`needs_sign_in`) or while
/// the gate has not let go of the window (`gate_held`). A client holds the
/// gate while the active instance will not work
/// ([`SyncLine::unusable`](systemprompt::screens::governance::SyncLine::unusable)) and lets
/// go when it answers again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameModel<K> {
    pub gated: bool,
    pub sidebar_open: bool,
    pub main: MainArea<K>,
}

impl<K: Clone> FrameModel<K> {
    #[must_use]
    pub fn new(
        needs_sign_in: bool,
        gate_held: bool,
        sidebar_open: bool,
        route: &Route<K>,
        current: Option<&SessionId>,
    ) -> Self {
        let main = match route {
            Route::Session => current.map_or(MainArea::Home, |id| MainArea::Session(id.clone())),
            Route::Settings { page } => MainArea::Settings { page: page.clone() },
            Route::Screen(key) => MainArea::Screen(key.clone()),
        };
        Self {
            gated: needs_sign_in || gate_held,
            sidebar_open,
            main,
        }
    }
}

/// The open project as the title bar's switcher names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectEntry {
    pub name: String,
    pub directory: PathBuf,
}

/// The title bar's model.
///
/// The app's name and channel come from the surface's
/// brand and are not part of it. `project` is `None` before a project is
/// open, `projects` counts what the switcher lists, and the extension entries
/// and governance pill are offered only while `signed_in`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleBarModel {
    pub sidebar_open: bool,
    pub project: Option<ProjectEntry>,
    pub projects: usize,
    pub signed_in: bool,
}

impl TitleBarModel {
    #[must_use]
    pub fn new(
        sidebar_open: bool,
        project: Option<(&str, &std::path::Path)>,
        projects: usize,
        needs_sign_in: bool,
    ) -> Self {
        Self {
            sidebar_open,
            project: project.map(|(name, directory)| ProjectEntry {
                name: name.to_owned(),
                directory: directory.to_path_buf(),
            }),
            projects,
            signed_in: !needs_sign_in,
        }
    }
}
