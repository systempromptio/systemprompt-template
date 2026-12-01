//! The inbox, the documents and the preferences.

use chrono::{DateTime, Utc};

use super::ListPhase;
use crate::platform::PushPermission;

/// One notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboxRow {
    pub id: String,
    pub title: String,
    pub body: String,
    pub at: DateTime<Utc>,
    pub unread: bool,
}

/// Where this device's push token stands with the instance.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PushRegistration {
    #[default]
    Unregistered,
    Registering,
    Registered,
    Failed {
        cause: String,
    },
}

/// The inbox's one line about notifications on this phone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushLine {
    Ask,
    Denied,
    Registering,
    Registered,
    Failed { cause: String },
}

impl PushLine {
    // Why: no line before the device has said, and none while allowed and
    // not yet registered (the token is on its way).
    #[must_use]
    pub fn of(permission: Option<PushPermission>, registration: &PushRegistration) -> Option<Self> {
        match (permission?, registration) {
            (PushPermission::NotAsked, _) => Some(Self::Ask),
            (PushPermission::Denied, _) => Some(Self::Denied),
            (PushPermission::Granted, PushRegistration::Unregistered) => None,
            (PushPermission::Granted, PushRegistration::Registering) => Some(Self::Registering),
            (PushPermission::Granted, PushRegistration::Registered) => Some(Self::Registered),
            (PushPermission::Granted, PushRegistration::Failed { cause }) => Some(Self::Failed {
                cause: cause.clone(),
            }),
        }
    }
}

/// The inbox. `marking` holds the ids of rows whose mark is in flight.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InboxModel {
    pub phase: ListPhase,
    pub rows: Vec<InboxRow>,
    pub unread: u32,
    pub fault: Option<String>,
    pub marking: Vec<String>,
    pub push: PushRegistration,
}

/// A folder or a document in a listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocRow {
    pub id: String,
    pub name: String,
    pub folder: bool,
    pub updated_at: Option<DateTime<Utc>>,
}

/// The documents listing: the folder open (none at the top) and whether
/// another page follows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocumentsModel {
    pub phase: ListPhase,
    pub rows: Vec<DocRow>,
    pub folder: Option<String>,
    pub more: bool,
}

/// One comment on a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentLine {
    pub id: String,
    pub author: String,
    pub body: String,
    pub at: Option<DateTime<Utc>>,
    pub resolved: bool,
}

/// One document: its body as paragraphs, its comments, the ids of comments
/// being resolved or reopened, and the faults of the body and of the last
/// comment change.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocumentModel {
    pub id: String,
    pub phase: ListPhase,
    pub name: String,
    pub path: Option<String>,
    pub body: Vec<String>,
    pub body_fault: Option<String>,
    pub comments: Vec<CommentLine>,
    pub commenting: bool,
    pub fault: Option<String>,
    pub settling: Vec<String>,
    pub settle_fault: Option<String>,
}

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
