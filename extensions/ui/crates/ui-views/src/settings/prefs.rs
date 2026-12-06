//! The person's appearance preferences beyond the scheme: layout, the
//! conversation, the colour theme, text and motion. Settings draws them
//! and hands each change to the host as one [`Pref`]; the host holds and
//! persists [`Prefs`] and hands `prefs.layout` to the frame.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::{Color, TextEdit};

use systemprompt_ui_sections::settings::Shift;

use crate::frame::{LayoutPrefs, TimelineWidth};

pub const DEFAULT_COLOUR_THEME: &str = "systemprompt";
pub const DEFAULT_ZOOM: u16 = 100;
// Why: the page-zoom levels a browser steps through, as percentages.
pub const ZOOM_STEPS: [u16; 11] = [50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200];
// Why: steps of the type scale from the theme's body size; 0 is the
// theme's own.
pub const FONT_STEPS: [i8; 5] = [-1, 0, 1, 2, 3];

// Why: how large the conversation's text draws, apart from the rest of the
// window: each size is a number of rungs up the theme's type scale.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ChatSize {
    #[default]
    Normal,
    Large,
    VeryLarge,
}

pub const CHAT_SIZES: [ChatSize; 3] = [ChatSize::Normal, ChatSize::Large, ChatSize::VeryLarge];

impl ChatSize {
    // Why: a stored value this build does not know (an edited file, a
    // retired size) reads as normal.
    #[must_use]
    pub fn size(stored: Option<&str>) -> Self {
        match stored {
            Some("large") => Self::Large,
            Some("xlarge") => Self::VeryLarge,
            _ => Self::Normal,
        }
    }

    // Why: normal stores nothing, so the default leaves no key behind.
    #[must_use]
    pub const fn choice(self) -> Option<&'static str> {
        match self {
            Self::Normal => None,
            Self::Large => Some("large"),
            Self::VeryLarge => Some("xlarge"),
        }
    }

    #[must_use]
    pub const fn rungs(self) -> usize {
        match self {
            Self::Normal => 0,
            Self::Large => 1,
            Self::VeryLarge => 2,
        }
    }
}

/// What a message written while a run is going does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum FollowUp {
    Queue,
    #[default]
    Steer,
}

/// Whether motion is reduced: as the system says, or always on or off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum MotionPref {
    #[default]
    System,
    On,
    Off,
}

impl MotionPref {
    #[must_use]
    pub const fn reduced(self, system: bool) -> bool {
        match self {
            Self::System => system,
            Self::On => true,
            Self::Off => false,
        }
    }
}

/// A colour theme's id, as the theme set names it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ColourThemeId(String);

impl ColourThemeId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for ColourThemeId {
    fn default() -> Self {
        Self::new(DEFAULT_COLOUR_THEME)
    }
}

/// A colour theme the host offers: its id, its name and four colours for
/// the swatch (ground, surface, accent, text).
#[derive(Debug, Clone, PartialEq)]
pub struct ColourTheme {
    pub id: ColourThemeId,
    pub name: String,
    pub swatch: [Color; 4],
}

/// One preference as it changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pref {
    Timeline(TimelineWidth),
    CollapseLong(bool),
    WrapCode(bool),
    ShowAgent(bool),
    FollowUp(FollowUp),
    ColourTheme(ColourThemeId),
    UiFont(String),
    CodeFont(String),
    FontSize(i8),
    ChatSize(ChatSize),
    Zoom(u16),
    ReduceMotion(MotionPref),
    SidebarPin(String, bool),
    SidebarMove(String, Shift),
}

impl Pref {
    #[must_use]
    pub const fn key(&self) -> &'static str {
        match self {
            Self::Timeline(_) => "timeline",
            Self::CollapseLong(_) => "collapse-long",
            Self::WrapCode(_) => "wrap-code",
            Self::ShowAgent(_) => "show-agent",
            Self::FollowUp(_) => "follow-up",
            Self::ColourTheme(_) => "colour-theme",
            Self::UiFont(_) => "ui-font",
            Self::CodeFont(_) => "code-font",
            Self::FontSize(_) => "font-size",
            Self::ChatSize(_) => "chat-size",
            Self::Zoom(_) => "zoom",
            Self::ReduceMotion(_) => "reduce-motion",
            Self::SidebarPin(..) => "sidebar-pin",
            Self::SidebarMove(..) => "sidebar-move",
        }
    }
}

// Why: one destination as the Sidebar group lists it: pinned rows in the
// sidebar's order first, then the rest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarPinRow {
    pub id: String,
    pub label: String,
    pub pinned: bool,
}

/// The current value of every preference. An empty font is the theme's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prefs {
    pub layout: LayoutPrefs,
    pub follow_up: FollowUp,
    pub colour_theme: ColourThemeId,
    pub ui_font: String,
    pub code_font: String,
    pub font_size: i8,
    pub chat_size: ChatSize,
    pub zoom: u16,
    pub reduce_motion: MotionPref,
    pub sidebar: Vec<SidebarPinRow>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            layout: LayoutPrefs::default(),
            follow_up: FollowUp::default(),
            colour_theme: ColourThemeId::default(),
            ui_font: String::new(),
            code_font: String::new(),
            font_size: 0,
            chat_size: ChatSize::Normal,
            zoom: DEFAULT_ZOOM,
            reduce_motion: MotionPref::default(),
            sidebar: Vec::new(),
        }
    }
}

impl Prefs {
    pub fn apply(&mut self, pref: Pref) {
        match pref {
            Pref::Timeline(v) => self.layout.timeline = v,
            Pref::CollapseLong(v) => self.layout.collapse_long_messages = v,
            Pref::WrapCode(v) => self.layout.wrap_code = v,
            Pref::ShowAgent(v) => self.layout.show_agent = v,
            Pref::FollowUp(v) => self.follow_up = v,
            Pref::ColourTheme(v) => self.colour_theme = v,
            Pref::UiFont(v) => self.ui_font = v,
            Pref::CodeFont(v) => self.code_font = v,
            Pref::FontSize(v) => self.font_size = v,
            Pref::ChatSize(v) => self.chat_size = v,
            Pref::Zoom(v) => self.zoom = v,
            Pref::ReduceMotion(v) => self.reduce_motion = v,
            Pref::SidebarPin(id, on) => {
                if let Some(row) = self.sidebar.iter_mut().find(|r| r.id == id) {
                    row.pinned = on;
                }
            },
            Pref::SidebarMove(..) => {},
        }
    }
}

/// How a preference change reaches the host's state.
pub type PrefSet<S> = fn(&mut S, Pref);

/// The font fields' text, which the host owns, and lenses onto it. The
/// host records `Pref::UiFont` and `Pref::CodeFont` as the text changes.
#[derive(Debug)]
pub struct FontFields<'a, S> {
    pub ui: &'a TextEdit,
    pub code: &'a TextEdit,
    pub ui_edit: fn(&mut S) -> &mut TextEdit,
    pub code_edit: fn(&mut S) -> &mut TextEdit,
}

/// Everything the Appearance page needs to draw the preferences.
///
/// Without `fonts` the font fields are absent; a preference whose key
/// (`Pref::key`) is `withheld` is one the host cannot apply, and its control is
/// not drawn.
#[derive(Debug)]
pub struct PrefsAccess<'a, S> {
    pub prefs: Prefs,
    pub themes: Vec<ColourTheme>,
    pub brands_switchable: bool,
    pub fonts: Option<FontFields<'a, S>>,
    pub set: PrefSet<S>,
    pub withheld: &'a [&'static str],
}

impl<S> PrefsAccess<'_, S> {
    #[must_use]
    pub fn offers(&self, key: &str) -> bool {
        !self.withheld.contains(&key)
    }
}

/// What the host may add to the settings page; the default adds nothing
/// and the page is drawn as before, in English.
///
/// Without `updates` the Updates section says this build does not update
/// itself; `locale` is the language the page speaks and the one its
/// language row shows as chosen.
#[derive(Debug)]
pub struct SettingsExtras<'a, S> {
    pub prefs: Option<PrefsAccess<'a, S>>,
    pub updates: Option<super::UpdatesAccess<'a, S>>,
    pub notifications: Option<Notifications<S>>,
    pub acting: Option<super::ActingAs>,
    pub locale: Locale,
}

impl<S> Default for SettingsExtras<'_, S> {
    fn default() -> Self {
        Self {
            prefs: None,
            updates: None,
            notifications: None,
            acting: None,
            locale: Locale::En,
        }
    }
}

/// The device's notification switch, for a host that takes them: whether
/// they are on and what a flip asks the host to do.
#[derive(Debug)]
pub struct Notifications<S> {
    pub on: bool,
    pub set: fn(&mut S, bool),
}
