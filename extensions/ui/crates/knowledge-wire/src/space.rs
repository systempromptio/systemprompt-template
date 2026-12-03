//! Knowledge spaces.

use crate::ids::KnowledgeSpaceId;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt_identifiers::UserId;

use super::properties::PropertySchema;

/// A knowledge space: one tree of documents written in a set of languages.
///
/// Its creator manages every document of the space, as administrators do,
/// whatever the grants say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeSpace {
    pub id: KnowledgeSpaceId,
    pub slug: String,
    pub name: String,
    pub default_lang: String,
    pub langs: Vec<String>,
    pub properties: PropertySchema,
    pub created_by: Option<UserId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// A space to create; the caller who creates it becomes its owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewKnowledgeSpace {
    pub slug: String,
    pub name: String,
    pub default_lang: String,
    pub langs: Vec<String>,
    #[serde(default)]
    pub properties: PropertySchema,
}

/// What may change in a space once it exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeSpaceEdit {
    pub name: String,
    pub properties: PropertySchema,
}
