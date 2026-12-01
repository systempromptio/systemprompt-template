//! The person's layout (where the tabs sit, the conversation's width and
//! which parts of a message show): its saved form in the window file, the
//! methods that change it, and the caption row each tab layout draws. The
//! palette, the menu bar and Settings > Appearance all change it through
//! the same methods, so they agree, and each change is written at once.

use serde::{Deserialize, Serialize};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::{
    LayoutPrefs, SizeClass, TabLayout, TabStrip, TimelineWidth, side_caption, side_tabs, tab_strip,
};
use systemprompt_ui_views::settings::{Pref, SaveState, SettingsSection, ThemeChoice};

use super::look::LOOK_KEYS;
use super::settings::SCHEME_KEY;
use super::{Effect, LiveApp, intents};

// Why: the save-state keys of the layout's controls, the keys Settings
// reads them by (`Pref::key`).
pub const LAYOUT_KEYS: [&str; 5] = [
    "tabs",
    "timeline",
    "collapse-long",
    "wrap-code",
    "show-agent",
];

/// Where the tabs sit, as the window file writes it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SavedTabs {
    #[default]
    Top,
    Side,
}

/// The conversation's width, as the window file writes it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SavedWidth {
    Focused,
    #[default]
    Comfortable,
    Wide,
}

/// The layout as the window file writes it; a field an older file lacks
/// reads as its default. Whether the side strip is open is the window's
/// sidebar, saved with the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedLayout {
    pub tabs: SavedTabs,
    pub timeline: SavedWidth,
    pub collapse_long_messages: bool,
    pub wrap_code: bool,
    pub show_agent: bool,
}

impl Default for SavedLayout {
    fn default() -> Self {
        LayoutPrefs::default().into()
    }
}

impl From<LayoutPrefs> for SavedLayout {
    fn from(l: LayoutPrefs) -> Self {
        Self {
            tabs: match l.tabs {
                TabLayout::TopTabs => SavedTabs::Top,
                TabLayout::SideTabs => SavedTabs::Side,
            },
            timeline: match l.timeline {
                TimelineWidth::Focused => SavedWidth::Focused,
                TimelineWidth::Comfortable => SavedWidth::Comfortable,
                TimelineWidth::Wide => SavedWidth::Wide,
            },
            collapse_long_messages: l.collapse_long_messages,
            wrap_code: l.wrap_code,
            show_agent: l.show_agent,
        }
    }
}

impl From<SavedLayout> for LayoutPrefs {
    fn from(s: SavedLayout) -> Self {
        Self {
            tabs: match s.tabs {
                SavedTabs::Top => TabLayout::TopTabs,
                SavedTabs::Side => TabLayout::SideTabs,
            },
            timeline: match s.timeline {
                SavedWidth::Focused => TimelineWidth::Focused,
                SavedWidth::Comfortable => TimelineWidth::Comfortable,
                SavedWidth::Wide => TimelineWidth::Wide,
            },
            collapse_long_messages: s.collapse_long_messages,
            wrap_code: s.wrap_code,
            show_agent: s.show_agent,
            ..Self::default()
        }
    }
}

// Why: Settings' `PrefSet`, so a change there takes the palette's path.
pub fn set_pref(app: &mut LiveApp, pref: Pref) {
    app.set_pref(pref);
}

// Why: the caption row the person's tab layout draws, and under side tabs
// the strip that leads the body.
pub(super) fn caption(
    app: &LiveApp,
    t: &'static Tokens,
    strip: &TabStrip<'_, LiveApp>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> (El, Option<El>) {
    match app.layout().tabs {
        TabLayout::TopTabs => (tab_strip(t, strip, size, intents::frame, layer), None),
        TabLayout::SideTabs => {
            let bar = side_caption(t, strip, size, intents::frame, layer);
            let side = side_tabs(t, strip, app.sidebar_open(), size, intents::frame, layer);
            (bar, Some(side))
        },
    }
}

impl LiveApp {
    #[must_use]
    pub const fn layout(&self) -> &LayoutPrefs {
        &self.settings.layout
    }

    // Why: the layout the frame draws: the person's, with the side strip
    // open while the window's sidebar is, which the strip's toggle and the
    // sidebar chord change and the window file keeps.
    #[must_use]
    pub fn frame_layout(&self) -> LayoutPrefs {
        LayoutPrefs {
            side_open: self.sidebar_open(),
            ..self.settings.layout
        }
    }

    pub fn set_tab_layout(&mut self, tabs: TabLayout) {
        self.set_pref(Pref::Tabs(tabs));
    }

    pub fn toggle_tab_layout(&mut self) {
        let next = match self.settings.layout.tabs {
            TabLayout::TopTabs => TabLayout::SideTabs,
            TabLayout::SideTabs => TabLayout::TopTabs,
        };
        self.set_tab_layout(next);
    }

    // Why: a layout or look preference is applied at once and written; a
    // choice this window does not draw is refused under its control with
    // the cause, not held as if it were.
    pub fn set_pref(&mut self, pref: Pref) {
        let key = pref.key();
        let mut next = self.settings.layout;
        let mut look = self.settings.look;
        match pref {
            Pref::Tabs(v) => next.tabs = v,
            Pref::Timeline(v) => next.timeline = v,
            Pref::CollapseLong(v) => next.collapse_long_messages = v,
            Pref::WrapCode(v) => next.wrap_code = v,
            Pref::ShowAgent(v) => next.show_agent = v,
            Pref::FollowUp(v) => look.follow_up = v,
            Pref::Zoom(v) => look.zoom = v,
            Pref::ReduceMotion(v) => look.reduce_motion = v,
            Pref::ColourTheme(_) | Pref::UiFont(_) | Pref::CodeFont(_) | Pref::FontSize(_) => {
                let cause = UNAPPLIED.to_owned();
                self.settings.saves.set(key, SaveState::Refused { cause });
                return;
            },
        }
        if next == self.settings.layout && look == self.settings.look {
            return;
        }
        self.settings.layout = next;
        self.settings.look = look;
        self.settings.saves.set(key, SaveState::Saving);
        let prefs = self.prefs();
        self.push(Effect::SavePrefs(prefs));
    }

    pub(super) fn set_theme(&mut self, choice: ThemeChoice) {
        if choice == self.settings.theme {
            return;
        }
        self.settings.theme = choice;
        self.settings.saves.set(SCHEME_KEY, SaveState::Saving);
        let prefs = self.prefs();
        self.push(Effect::SavePrefs(prefs));
    }

    // Why: the window file holds the scheme, the layout and the look; a write that
    // failed puts back the ones last written and says why under the
    // controls that were saving.
    pub(super) fn prefs_saved(&mut self, result: Result<(), String>) {
        let saving: Vec<&str> = LAYOUT_KEYS
            .into_iter()
            .chain(LOOK_KEYS)
            .filter(|key| self.settings.saves.get(key) == SaveState::Saving)
            .collect();
        match result {
            Ok(()) => {
                self.settings.written = self.settings.theme;
                self.settings.written_layout = self.settings.layout;
                self.settings.written_look = self.settings.look;
                self.settings.saves.set(SCHEME_KEY, SaveState::Saved);
                for key in saving {
                    self.settings.saves.set(key, SaveState::Saved);
                }
            },
            Err(cause) => {
                if !self.settings_open() {
                    let subject =
                        super::toasts::ToastSubject::Settings(SettingsSection::Appearance);
                    self.toast_failure(
                        super::toasts::PREFS_NOT_SAVED,
                        cause.clone(),
                        Some(subject),
                    );
                }
                self.settings.theme = self.settings.written;
                self.settings.layout = self.settings.written_layout;
                self.settings.look = self.settings.written_look;
                for key in saving {
                    let cause = cause.clone();
                    self.settings.saves.set(key, SaveState::Refused { cause });
                }
                self.settings
                    .saves
                    .set(SCHEME_KEY, SaveState::Refused { cause });
            },
        }
    }
}


const UNAPPLIED: &str = "This window does not offer this choice.";
