//! Settings, opened from the sidebar foot.
//!
//! At Regular and Wide one page in the main area (a sidebar of its pages beside
//! the open page); at Compact a list page whose rows open each page at once,
//! with an edge swipe back. Every control saves as it changes, shows the save
//! in flight and, on a refusal, shows the value it went back to with the cause.

mod about;
mod account;
mod acting;
mod agents;
mod appearance;
mod appearance_layout;
mod appearance_sidebar;
mod appearance_text;
mod bindings;
mod catalog;
mod choice;
mod editor;
pub mod grouped;
mod layout;
mod model;
mod nav;
mod notifications;
mod page;
mod prefs;
mod push;
mod rules;
mod save;
mod servers;
mod shortcuts;
mod strings;
mod updates;

pub use acting::ActingAs;
pub use appearance::LANGUAGE_KEY;
pub use appearance_sidebar::SIDEBAR_KEY;
pub use catalog::{AgentRow, CatalogSource, ServerRow, ServerState, SettingsCatalog, SkillRow};
pub use editor::{DraftErrors, validate};
pub use model::{
    AboutFacts, AccountFacts, ModelChoice, RuleDraft, RuleRow, SaveBook, SaveState, SettingsModel,
    SettingsOffers,
};
pub use nav::{offered, offered_in};
pub use notifications::PUSH_KEY;
pub use page::{
    SECTION_HEADING, SETTINGS_KEY, settings, settings_list, settings_list_in, settings_section,
    settings_with,
};
pub use prefs::{
    CHAT_SIZES, ChatSize, ColourTheme, ColourThemeId, DEFAULT_COLOUR_THEME, DEFAULT_ZOOM,
    FONT_STEPS, FollowUp, FontFields, MotionPref, Notifications, Pref, PrefSet, Prefs, PrefsAccess,
    SettingsExtras, SidebarPinRow, ZOOM_STEPS,
};
pub use shortcuts::{ShortcutGroup, ShortcutRow, shortcut_groups_in};
pub use updates::UpdatesAccess;

use systemprompt_models::session::rules::Action;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::TextEdit;
pub use systemprompt_ui_sections::settings::{SettingsSection, Shift, ThemeChoice};

use crate::transcript::RowRef;

/// What a press or a key in settings asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsIntent {
    OpenSection(SettingsSection),
    Back,
    SwitchInstance,
    SignOut,
    SetDefaultModel(RowRef),
    SetDefaultAgent(RowRef),
    SetDraftAction(Action),
    AddRule,
    RemoveRule(RowRef),
    SetTheme(ThemeChoice),
    SetBrand(Embedded),
    CopyDiagnostics,
    RetryLoad,
    SetLocale(Locale),
    RenewSession,
    CancelRenew,
}

/// How settings hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, SettingsIntent);

/// The host's lenses onto the text it owns and its intent handler.
#[derive(Debug)]
pub struct SettingsHost<S> {
    pub send: Dispatch<S>,
    pub governance: crate::governance::Dispatch<S>,
    pub permission: fn(&mut S) -> &mut TextEdit,
    pub pattern: fn(&mut S) -> &mut TextEdit,
    pub search: fn(&mut S) -> &mut TextEdit,
}

impl<S> Clone for SettingsHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for SettingsHost<S> {}
