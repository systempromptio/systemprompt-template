//! The preferences.

use super::ListPhase;

/// The scheme the person chose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeWord {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeWord {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    #[must_use]
    pub const fn dark(self) -> Option<bool> {
        match self {
            Self::System => None,
            Self::Light => Some(false),
            Self::Dark => Some(true),
        }
    }
}

/// The preferences.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PreferencesModel {
    pub phase: ListPhase,
    pub theme: ThemeWord,
    pub notifications: bool,
    pub instance: String,
    pub version: String,
    pub build: String,
    pub core_version: String,
    pub save_failed: bool,
    pub signing_out: bool,
}
