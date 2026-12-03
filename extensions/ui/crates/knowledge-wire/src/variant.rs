//! Language variants of a document and their revisions.

use crate::ids::KnowledgeDocumentId;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt_identifiers::{ContentHash, UserId};

use super::properties::PropertyValues;

/// The free front matter of a variant, kept exactly as written.
// Why: front matter is author-defined with no schema; only the typed
// properties are checked, so this stays an open JSON object.
pub type KnowledgeFrontMatter = serde_json::Map<String, serde_json::Value>;

/// The content of one language of a document.
///
/// `content_hash` covers what the indexer reads (title, description and
/// body); `revision` counts the writes of this variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeVariant {
    pub document: KnowledgeDocumentId,
    pub lang: String,
    pub title: String,
    pub description: String,
    pub body: String,
    pub front_matter: KnowledgeFrontMatter,
    pub properties: PropertyValues,
    pub content_hash: ContentHash,
    pub revision: i32,
    pub updated_by: Option<UserId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// A write of a variant: the whole content, replacing the previous one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeVariantWrite {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub front_matter: KnowledgeFrontMatter,
    #[serde(default)]
    pub properties: PropertyValues,
}

/// One past write of a variant, as it was written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeRevision {
    pub document: KnowledgeDocumentId,
    pub lang: String,
    pub number: i32,
    pub title: String,
    pub description: String,
    pub body: String,
    pub front_matter: KnowledgeFrontMatter,
    pub properties: PropertyValues,
    pub content_hash: ContentHash,
    pub author: Option<UserId>,
    pub created_at: DateTime<Utc>,
}
