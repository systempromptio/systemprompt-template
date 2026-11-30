//! Settings, opened from the sidebar foot. At Regular and Wide one page in
//! the main area (the title, the sections as tabs, the open section); at
//! Compact a list page that pushes each section from the trailing edge,
//! with an edge swipe back and a shared header whose title flies between
//! the list row and the page header. Every control saves as it changes,
//! shows the save in flight and, on a refusal, shows the value it went back
//! to with the cause.

mod about;
mod account;
mod appearance;
mod bindings;
mod choice;
mod editor;
mod model;
mod nav;
mod page;
mod push;
mod rules;
mod save;
mod shortcuts;
mod strings;

pub use bindings::settings_bindings;
pub use editor::{DraftErrors, validate};
pub use model::{
    AboutFacts, AccountFacts, ModelChoice, RuleDraft, RuleRow, SaveBook, SaveState, SettingsModel,
};
pub use nav::offered;
pub use page::{SECTION_HEADING, SETTINGS_KEY, section_match, settings};
pub use shortcuts::{ShortcutGroup, ShortcutRow, shortcut_groups};

use systemprompt_engine::config::Action;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// A section of the settings page, in the order the list shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsSection {
    Account,
    Models,
    Permissions,
    Appearance,
    Shortcuts,
    About,
}

impl SettingsSection {
    pub const ALL: [Self; 6] = [
        Self::Account,
        Self::Models,
        Self::Permissions,
        Self::Appearance,
        Self::Shortcuts,
        Self::About,
    ];

    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::Models => "models",
            Self::Permissions => "permissions",
            Self::Appearance => "appearance",
            Self::Shortcuts => "shortcuts",
            Self::About => "about",
        }
    }
}

/// The colour scheme the person picks. Core's own choice type sits behind
/// its preferences feature, which this workspace does not link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// What a press or a key in settings asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsIntent {
    OpenSection(SettingsSection),
    Back,
    SwitchInstance,
    SignOut,
    SetDefaultModel(RowRef),
    SetDraftAction(Action),
    AddRule,
    RemoveRule(RowRef),
    SetTheme(ThemeChoice),
    SetBrand(Embedded),
    CopyDiagnostics,
    RetryLoad,
}

/// How settings hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, SettingsIntent);

/// The host's lenses onto the text it owns and its intent handler.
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
