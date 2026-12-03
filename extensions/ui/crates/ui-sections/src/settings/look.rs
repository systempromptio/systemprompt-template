//! The facts of the pages about the device itself: how the app looks, what
//! may reach the device, the build it is and whether a newer one waits.

use systemprompt_ui_components::locale::Locale;

use super::model::{MotionChoice, TextStep, ThemeChoice};
use crate::row::RowRef;

/// A colour theme the host offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColourThemeRow {
    pub id: RowRef,
    pub name: String,
}

/// How the app looks and speaks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Look {
    pub scheme: ThemeChoice,
    pub theme: RowRef,
    pub themes: Vec<ColourThemeRow>,
    pub text: TextStep,
    pub motion: MotionChoice,
    pub language: Locale,
}

/// Whether the device lets the app notify.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PushPermission {
    #[default]
    Unknown,
    NotAsked,
    Granted,
    Denied,
}

/// A kind of notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeCategory {
    Approvals,
    Replies,
    Runs,
    Mentions,
}

impl NoticeCategory {
    pub const ALL: [Self; 4] = [Self::Approvals, Self::Replies, Self::Runs, Self::Mentions];
}

/// What may reach the device while the app is not in front.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PushFacts {
    pub permission: PushPermission,
    pub on: bool,
    pub categories: Vec<(NoticeCategory, bool)>,
}

/// The build this app is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AboutFacts {
    pub version: String,
    pub build: String,
    pub core: String,
}

/// How the running version stands against what is published.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateState {
    // Why: the host is not told whether a newer build exists.
    #[default]
    Unknown,
    Current,
    Available,
    Required {
        minimum: String,
    },
}

/// The version running and whether the store holds a newer one.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UpdateFacts {
    pub version: String,
    pub build: String,
    pub state: UpdateState,
}
