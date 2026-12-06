//! Settings: who is signed in where, what the instance offers, how the app
//! looks and what reaches the device, as every host holds them.
//!
//! [`SettingsState`] is the section: each page's facts as last read, the
//! page and the sheet shown, and every change drawn before the host has kept
//! it. A view sends a [`SettingsIntent`]; [`dispatch`] moves the state and
//! hands the host a [`SettingsRequest`] through its [`SettingsPort`]; the
//! host carries it out its own way and gives back a [`SettingsAnswer`],
//! which [`answer`] takes in. A request a host cannot serve is answered
//! `Refused` with [`SettingsProblem::Withheld`], and the page says why.

pub mod catalogue;
pub mod intent;
pub mod look;
pub mod model;
pub mod port;
pub mod problem;
pub mod reduce;
pub mod sidebar;
pub mod state;
pub mod words;

pub use catalogue::{
    AccountFacts, AgentCatalogue, AgentRow, ApprovalDefault, InstanceRow, ModelCatalogue,
    ModelChoice, PolicyFacts, PolicySource, RunsOn, ServerRow, ServerState, SyncState,
};
pub use intent::{Change, SettingsIntent};
pub use look::{
    AboutFacts, ColourThemeRow, Look, NoticeCategory, PushFacts, PushPermission, UpdateFacts,
    UpdateState,
};
pub use model::{Device, FormFactor, Input, MotionChoice, SettingsSection, TextStep, ThemeChoice};
pub use port::{SettingsAnswer, SettingsAsked, SettingsPort, SettingsRequest};
pub use problem::{SettingsCapability, SettingsNotice, SettingsNoticeTitle, SettingsProblem};
pub use reduce::{answer, dispatch, enter};
pub use sidebar::{
    Arranged, DEFAULT_PINNED, SETTINGS_DESTINATION, Shift, SidebarChange, SidebarPins,
};
pub use state::{ChoiceTicket, Held, PendingChoice, SettingsState, Sheet};
pub use words::SettingsSay;
