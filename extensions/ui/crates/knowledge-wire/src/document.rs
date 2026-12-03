//! Knowledge documents: the nodes of a space's tree.

use std::fmt;
use std::str::FromStr;

use crate::ids::{KnowledgeDocumentId, KnowledgeSpaceId};
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt_identifiers::UserId;

/// How a document takes part in the retrieval index.
///
/// `Default` follows the eligibility rules; `Always` and `Never` force it in
/// or out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RagMode {
    #[default]
    Default,
    Always,
    Never,
}

impl RagMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Always => "always",
            Self::Never => "never",
        }
    }
}

impl fmt::Display for RagMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for RagMode {
    type Err = UnknownRagMode;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "default" => Ok(Self::Default),
            "always" => Ok(Self::Always),
            "never" => Ok(Self::Never),
            other => Err(UnknownRagMode(other.to_owned())),
        }
    }
}

/// A stored retrieval mode the vocabulary does not know.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown retrieval mode `{0}`")]
pub struct UnknownRagMode(pub String);

/// A document of a space's tree.
///
/// Siblings are ordered by `position`; a trashed document keeps its place
/// until it is restored, and with `inherit_access` off it takes no access
/// from its parent or its space.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeDocument {
    pub id: KnowledgeDocumentId,
    pub space: KnowledgeSpaceId,
    pub parent: Option<KnowledgeDocumentId>,
    pub position: i32,
    pub slug: String,
    pub icon: Option<String>,
    pub rag_mode: RagMode,
    pub inherit_access: bool,
    pub created_by: Option<UserId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub trashed_at: Option<DateTime<Utc>>,
}

/// A document to create; without a `position` it goes after its siblings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewKnowledgeDocument {
    pub space: KnowledgeSpaceId,
    #[serde(default)]
    pub parent: Option<KnowledgeDocumentId>,
    #[serde(default)]
    pub position: Option<i32>,
    pub slug: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub rag_mode: RagMode,
}

/// Where a document moves inside its own space.
///
/// `parent: None` is the top level; without a `position` it goes after its
/// new siblings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeDocumentMove {
    #[serde(default)]
    pub parent: Option<KnowledgeDocumentId>,
    #[serde(default)]
    pub position: Option<i32>,
}
