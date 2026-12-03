//! What a press or a key in Settings asks for, and the one shape every
//! saved choice has.

use systemprompt_ui_components::locale::Locale;

use super::catalogue::ApprovalDefault;
use super::look::NoticeCategory;
use super::model::{MotionChoice, SettingsSection, TextStep, ThemeChoice};
use super::problem::SettingsCapability;
use crate::row::RowRef;

/// One choice as it changes. The same value names what to put back when the
/// host refuses it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Scheme(ThemeChoice),
    Theme(RowRef),
    Text(TextStep),
    Motion(MotionChoice),
    Language(Locale),
    Model(Option<RowRef>),
    Agent(Option<RowRef>),
    Push(bool),
    Category(NoticeCategory, bool),
    Approval(ApprovalDefault),
}

impl Change {
    #[must_use]
    pub const fn capability(&self) -> SettingsCapability {
        match self {
            Self::Scheme(_) => SettingsCapability::Scheme,
            Self::Theme(_) => SettingsCapability::ColourTheme,
            Self::Text(_) => SettingsCapability::TextSize,
            Self::Motion(_) => SettingsCapability::Motion,
            Self::Language(_) => SettingsCapability::Language,
            Self::Model(_) => SettingsCapability::DefaultModel,
            Self::Agent(_) => SettingsCapability::DefaultAgent,
            Self::Push(_) => SettingsCapability::Push,
            Self::Category(..) => SettingsCapability::Categories,
            Self::Approval(_) => SettingsCapability::ApprovalDefault,
        }
    }
}

/// What a press or a key in a Settings view asks the section to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsIntent {
    Open(SettingsSection),
    Back,
    Retry,
    Set(Change),
    ShowInstances,
    AddInstance,
    SubmitInstance,
    SwitchTo(RowRef),
    AskSignOut,
    ConfirmSignOut,
    CloseSheet,
    AllowPush,
    OpenNotificationSettings,
    CopyDiagnostics,
    OpenLicences,
    OpenStore,
}
