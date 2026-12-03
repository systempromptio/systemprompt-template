//! The documents and the preferences.

use chrono::{DateTime, Utc};

use super::ListPhase;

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
