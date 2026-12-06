//! What the live window saves when it quits and reads when it opens:
//!
//! core's window restore (size, maximised, the sidebar, the open session as its
//! route), the project the sessions belong to and those opened lately, the
//! model last chosen, the open sessions, the colour scheme chosen in Settings,
//! the two sides of the conversation (open, and how wide), the layout
//! (`layout`), the look (`look`), the update's choices (`update`) and the
//! destinations pinned to the sidebar (`sidebar`).
//!
//! A file that is missing or unreadable opens as a first launch.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use systemprompt_ui_screens::window_restore::{
    MIN_HEIGHT, MIN_WIDTH, Rect, SidebarRestore, WindowRestore,
};
use systemprompt_ui_sections::settings::DEFAULT_PINNED;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::settings::{LANGUAGE_KEY, SaveState, ThemeChoice};

use super::LiveApp;
use super::drive::ui::SavedPanes;
use super::layout::SavedLayout;
use super::look::SavedLook;
use super::paths::write_whole;
use super::update::SavedUpdate;
use super::work::WorkRestore;

pub const FIRST_SIZE: (f32, f32) = (1280.0, 800.0);
const SIDEBAR_WIDTH: f32 = 280.0;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Prefs {
    pub window: Option<WindowRestore>,
    pub project: Option<PathBuf>,
    pub model: Option<String>,
    #[serde(default)]
    pub recent_models: Vec<String>,
    #[serde(default)]
    pub recent_projects: Vec<PathBuf>,
    #[serde(default)]
    pub tabs: Vec<String>,
    #[serde(default)]
    pub scheme: SavedScheme,
    #[serde(default)]
    pub work: Option<WorkRestore>,
    // Why: a window file from before the working pane saved its details
    // panel here; it is read to open the pane and never written again.
    #[serde(default, skip_serializing)]
    pub inspector: bool,
    #[serde(default)]
    pub layout: SavedLayout,
    #[serde(default)]
    pub look: SavedLook,
    #[serde(default)]
    pub update: SavedUpdate,
    // Why: the language tag (`en`, `es`, `fr`, `nl`); absent opens in the
    // system's language, or English.
    #[serde(default)]
    pub language: Option<String>,
    // Why: the open document's panes (the index and the drawer, how wide
    // each is, the comment marks), kept per window.
    #[serde(default, skip_serializing_if = "SavedPanes::is_default")]
    pub drive_panes: SavedPanes,
    // Why: the destinations pinned to the sidebar's foot, in order; a file
    // from before the choice opens on the default pins.
    #[serde(default)]
    pub sidebar: SavedSidebar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SavedSidebar(pub Vec<String>);

impl Default for SavedSidebar {
    fn default() -> Self {
        Self(DEFAULT_PINNED.iter().map(|id| (*id).to_owned()).collect())
    }
}

/// The colour scheme as the window file writes it; the views' choice type
/// has no serde form.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SavedScheme {
    #[default]
    System,
    Light,
    Dark,
}

impl From<SavedScheme> for ThemeChoice {
    fn from(scheme: SavedScheme) -> Self {
        match scheme {
            SavedScheme::System => Self::System,
            SavedScheme::Light => Self::Light,
            SavedScheme::Dark => Self::Dark,
        }
    }
}

impl From<ThemeChoice> for SavedScheme {
    fn from(choice: ThemeChoice) -> Self {
        match choice {
            ThemeChoice::System => Self::System,
            ThemeChoice::Light => Self::Light,
            ThemeChoice::Dark => Self::Dark,
        }
    }
}

#[must_use]
pub const fn first_window() -> WindowRestore {
    WindowRestore {
        frame: Rect {
            x: 0.0,
            y: 0.0,
            width: FIRST_SIZE.0,
            height: FIRST_SIZE.1,
        },
        maximised: false,
        sidebar: SidebarRestore {
            width: SIDEBAR_WIDTH,
            open: true,
        },
        route: None,
    }
}

impl Prefs {
    #[must_use]
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    // Why: the size the window opens at. Rune reads no display list before
    // its window exists, so only the minimum applies to a saved frame.
    #[must_use]
    pub fn size(&self) -> (f32, f32) {
        self.window.as_ref().map_or(FIRST_SIZE, |w| {
            let r = w.clamp_to_screen(&[]);
            (r.width.max(MIN_WIDTH), r.height.max(MIN_HEIGHT))
        })
    }

    #[must_use]
    pub fn locale(&self) -> Locale {
        let system = std::env::var_os("LANG");
        Locale::choose(
            self.language.as_deref(),
            system.as_deref().and_then(std::ffi::OsStr::to_str),
        )
    }

    #[must_use]
    pub fn maximised(&self) -> bool {
        self.window.as_ref().is_some_and(|w| w.maximised)
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        write_whole(path, &bytes)
    }
}

impl LiveApp {
    // Why: what the window saves: core's window restore with the open
    // session as its route, and the choices the next launch starts from.
    #[must_use]
    pub fn prefs(&self) -> Prefs {
        let mut window = self.window.clone();
        window.route = self.current().map(|id| id.as_str().to_owned());
        Prefs {
            window: Some(window),
            project: self.project.clone(),
            model: self.model.clone(),
            recent_models: self.recent_models.clone(),
            recent_projects: self.recent_projects.clone(),
            tabs: self
                .opened
                .ids()
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect(),
            scheme: self.settings.theme.into(),
            work: Some(self.work.save()),
            inspector: false,
            layout: SavedLayout::from(self.settings.layout).with_chat_size(self.settings.chat_size),
            look: self.settings.look.into(),
            update: self.update.saved.clone(),
            language: Some(self.locale.tag().to_owned()),
            drive_panes: self.drive.ui.workspace.saved(),
            sidebar: SavedSidebar(self.settings.sidebar.ids().to_vec()),
        }
    }

    // Why: the Settings language row; every view reads the one choice.
    pub(super) fn set_locale(&mut self, locale: Locale) {
        if locale == self.locale {
            return;
        }
        self.locale = locale;
        self.spread_locale();
        self.settings.saves.set(LANGUAGE_KEY, SaveState::Saving);
        let prefs = self.prefs();
        self.push(super::Effect::SavePrefs(prefs));
    }

    // Why: the held view states carry their own language field.
    pub(super) fn spread_locale(&mut self) {
        self.composer.locale = self.locale;
        self.transcript.locale = self.locale;
        self.dock.locale = self.locale;
        self.picker.locale = self.locale;
        self.drive.page.locale = self.locale;
        self.desks.set_locale(self.locale);
        if let Some(preview) = self.drive.page.preview.as_mut() {
            preview.locale = self.locale;
        }
        for view in self.work.artifacts.values_mut() {
            view.locale = self.locale;
        }
    }
}
