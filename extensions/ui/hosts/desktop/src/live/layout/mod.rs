//! The person's layout (the conversation's width and which parts of a message
//! show): its saved form in the window file and the methods that change it.
//!
//! The palette, the menu bar and Settings > Appearance all change it through
//! the same methods, so they agree, and each change is written at once.

use serde::{Deserialize, Serialize};
use systemprompt_ui_views::frame::{LayoutPrefs, TimelineWidth};
use systemprompt_ui_views::settings::{ChatSize, Pref, SaveState, SettingsSection, ThemeChoice};

use super::error::LiveError;
use super::look::LOOK_KEYS;
use super::settings::SCHEME_KEY;
use super::{Effect, LiveApp, SettingsState};

mod chat;

pub use chat::{ChatTokens, SavedChatSize, chat_scaled};

// Why: the save-state keys of the layout's controls, the keys Settings
// reads them by (`Pref::key`).
pub const LAYOUT_KEYS: [&str; 5] = [
    "timeline",
    "collapse-long",
    "wrap-code",
    "show-agent",
    "chat-size",
];

/// The conversation's width, as the window file writes it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SavedWidth {
    Focused,
    #[default]
    Comfortable,
    Wide,
}

/// The layout as the window file writes it; a missing field reads as its
/// default and an unknown one is passed over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedLayout {
    pub timeline: SavedWidth,
    pub collapse_long_messages: bool,
    pub wrap_code: bool,
    pub show_agent: bool,
    #[serde(skip_serializing_if = "chat_is_normal")]
    pub chat_size: SavedChatSize,
}

// Why: normal writes no key, so a window file stays as it was.
fn chat_is_normal(size: &SavedChatSize) -> bool {
    size.0 == ChatSize::Normal
}

impl SavedLayout {
    #[must_use]
    pub const fn chat_size(&self) -> ChatSize {
        self.chat_size.0
    }

    #[must_use]
    pub const fn with_chat_size(self, size: ChatSize) -> Self {
        Self {
            chat_size: SavedChatSize(size),
            ..self
        }
    }
}

impl SettingsState {
    #[must_use]
    pub fn with_chat_size(self, chat_size: ChatSize) -> Self {
        Self {
            chat_size,
            written_chat_size: chat_size,
            ..self
        }
    }
}

impl Default for SavedLayout {
    fn default() -> Self {
        LayoutPrefs::default().into()
    }
}

impl From<LayoutPrefs> for SavedLayout {
    fn from(l: LayoutPrefs) -> Self {
        Self {
            timeline: match l.timeline {
                TimelineWidth::Focused => SavedWidth::Focused,
                TimelineWidth::Comfortable => SavedWidth::Comfortable,
                TimelineWidth::Wide => SavedWidth::Wide,
            },
            collapse_long_messages: l.collapse_long_messages,
            wrap_code: l.wrap_code,
            show_agent: l.show_agent,
            chat_size: SavedChatSize::default(),
        }
    }
}

impl From<SavedLayout> for LayoutPrefs {
    fn from(s: SavedLayout) -> Self {
        Self {
            timeline: match s.timeline {
                SavedWidth::Focused => TimelineWidth::Focused,
                SavedWidth::Comfortable => TimelineWidth::Comfortable,
                SavedWidth::Wide => TimelineWidth::Wide,
            },
            collapse_long_messages: s.collapse_long_messages,
            wrap_code: s.wrap_code,
            show_agent: s.show_agent,
        }
    }
}

// Why: Settings' `PrefSet`, so a change there takes the palette's path.
pub fn set_pref(app: &mut LiveApp, pref: Pref) {
    app.set_pref(pref);
}

impl LiveApp {
    #[must_use]
    pub const fn layout(&self) -> &LayoutPrefs {
        &self.settings.layout
    }

    #[must_use]
    pub const fn chat_size(&self) -> ChatSize {
        self.settings.chat_size
    }

    // Why: the layout the frame draws, the person's as saved.
    #[must_use]
    pub const fn frame_layout(&self) -> LayoutPrefs {
        self.settings.layout
    }

    // Why: a layout or look preference is applied at once and written; a
    // choice this window does not draw is refused under its control with
    // the cause, not held as if it were.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Settings' PrefSet fn pointer hands the preference over by value"
    )]
    pub fn set_pref(&mut self, pref: Pref) {
        if let Pref::SidebarPin(..) | Pref::SidebarMove(..) = pref {
            self.set_sidebar_pins(&pref);
            return;
        }
        let key = pref.key();
        let mut next = self.settings.layout;
        let mut look = self.settings.look;
        let mut chat = self.settings.chat_size;
        match pref {
            Pref::Timeline(v) => next.timeline = v,
            Pref::CollapseLong(v) => next.collapse_long_messages = v,
            Pref::WrapCode(v) => next.wrap_code = v,
            Pref::ShowAgent(v) => next.show_agent = v,
            Pref::ChatSize(v) => chat = v,
            Pref::FollowUp(v) => look.follow_up = v,
            Pref::Zoom(v) => look.zoom = v,
            Pref::ReduceMotion(v) => look.reduce_motion = v,
            Pref::SidebarPin(..) | Pref::SidebarMove(..) => return,
            Pref::ColourTheme(_) | Pref::UiFont(_) | Pref::CodeFont(_) | Pref::FontSize(_) => {
                let cause = UNAPPLIED.to_owned();
                self.settings.saves.set(key, SaveState::Refused { cause });
                return;
            },
        }
        if next == self.settings.layout
            && look == self.settings.look
            && chat == self.settings.chat_size
        {
            return;
        }
        self.settings.layout = next;
        self.settings.chat_size = chat;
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
    pub(super) fn prefs_saved(&mut self, result: Result<(), LiveError>) {
        let saving: Vec<&str> = LAYOUT_KEYS
            .into_iter()
            .chain(LOOK_KEYS)
            .chain([systemprompt_ui_views::settings::LANGUAGE_KEY])
            .filter(|key| self.settings.saves.get(key) == SaveState::Saving)
            .collect();
        match result {
            Ok(()) => {
                self.settings.written = self.settings.theme;
                self.settings.written_layout = self.settings.layout;
                self.settings.written_look = self.settings.look;
                self.settings.written_chat_size = self.settings.chat_size;
                self.settings.saves.set(SCHEME_KEY, SaveState::Saved);
                for key in saving {
                    self.settings.saves.set(key, SaveState::Saved);
                }
            },
            Err(cause) => {
                let cause = cause.to_string();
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
                self.settings.chat_size = self.settings.written_chat_size;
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
