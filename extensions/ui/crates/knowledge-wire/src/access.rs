//! Access to knowledge documents: levels, subjects and grants.
//!
//! A grant names a subject and a level, on a space or on one of its
//! documents. What a document resolves to (the access closure) is computed by
//! the server from the tree and every grant of the space; these are the
//! types it is stored, listed and changed as.

use std::fmt;

use crate::ids::{KnowledgeDocumentId, KnowledgeSpaceId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt_identifiers::UserId;

use super::input::KnowledgeInputError;

/// What a subject may do with a document.
///
/// Ordered: `Manage` covers `Write`, which covers `Read`; `NoAccess`
/// (`none`) only takes inherited access away.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum KnowledgeLevel {
    #[serde(rename = "none")]
    NoAccess,
    Read,
    Write,
    Manage,
}

impl KnowledgeLevel {
    #[must_use]
    pub const fn as_db(self) -> i16 {
        match self {
            Self::NoAccess => 0,
            Self::Read => 1,
            Self::Write => 2,
            Self::Manage => 3,
        }
    }
}

/// Who a grant names: a user, a role or a group.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum KnowledgeSubjectKind {
    User,
    Role,
    Group,
}

impl KnowledgeSubjectKind {
    #[must_use]
    pub const fn as_db(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Role => "role",
            Self::Group => "group",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "user" => Some(Self::User),
            "role" => Some(Self::Role),
            "group" => Some(Self::Group),
            _ => None,
        }
    }
}

impl fmt::Display for KnowledgeSubjectKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_db())
    }
}

/// A user id, a role name or a group id, with its kind.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
pub struct KnowledgeSubject {
    pub kind: KnowledgeSubjectKind,
    pub id: String,
}

const SUBJECT_MAX: usize = 255;

impl KnowledgeSubject {
    #[must_use]
    pub fn user(user: &UserId) -> Self {
        Self {
            kind: KnowledgeSubjectKind::User,
            id: user.as_str().to_owned(),
        }
    }

    #[must_use]
    pub fn role(role: &str) -> Self {
        Self {
            kind: KnowledgeSubjectKind::Role,
            id: role.to_owned(),
        }
    }

    #[must_use]
    pub fn group(group: &str) -> Self {
        Self {
            kind: KnowledgeSubjectKind::Group,
            id: group.to_owned(),
        }
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        (1..=SUBJECT_MAX).contains(&self.id.chars().count())
    }

    pub fn check(&self) -> Result<(), KnowledgeInputError> {
        if self.is_valid() {
            Ok(())
        } else {
            Err(KnowledgeInputError::InvalidSubject)
        }
    }
}

/// A grant on a space (`document: None`) or on one of its documents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeGrant {
    pub space: KnowledgeSpaceId,
    pub document: Option<KnowledgeDocumentId>,
    pub subject: KnowledgeSubject,
    pub level: KnowledgeLevel,
}

/// One row of the access closure: `subject` reaches `document` at `level`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeAccessEntry {
    pub document: KnowledgeDocumentId,
    pub subject: KnowledgeSubject,
    pub level: KnowledgeLevel,
}

/// A subject and the level it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeSubjectLevel {
    pub subject: KnowledgeSubject,
    pub level: KnowledgeLevel,
}

/// A document's place in its tree and whether it inherits access.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeTreeNode {
    pub id: KnowledgeDocumentId,
    pub parent: Option<KnowledgeDocumentId>,
    pub inherit_access: bool,
}

/// What the access panel shows for a space or one of its documents.
///
/// `own` are the grants written on the target, `inherited` what it takes
/// from above, and `effective` the closure rows it resolves to, the owner
/// and administrators included.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeAccessPanel {
    pub space: KnowledgeSpaceId,
    pub document: Option<KnowledgeDocumentId>,
    pub inherit_access: bool,
    pub own: Vec<KnowledgeGrant>,
    pub inherited: Vec<KnowledgeSubjectLevel>,
    pub effective: Vec<KnowledgeAccessEntry>,
    pub caller_level: Option<KnowledgeLevel>,
}

/// A grant to write: the subject and its new level on the panel's target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeGrantChange {
    pub subject: KnowledgeSubject,
    pub level: KnowledgeLevel,
}

/// Turning a document's inheritance on or off.
///
/// With `copy_inherited`, turning it off first writes what the document
/// inherited as its own grants, so its access stays the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeInheritChange {
    pub inherit: bool,
    #[serde(default)]
    pub copy_inherited: bool,
}
