//! The request and reply bodies of the knowledge routes and tools.
//!
//! The tree, a document as read, a save with its expected revision, search,
//! answers, files and the admin console figures: the shapes the HTTP routes,
//! the MCP tools and the desktop and phone clients exchange beside the
//! stored types of the sibling modules.

use crate::ids::{KnowledgeAssetId, KnowledgeDocumentId, KnowledgeSpaceId};
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use systemprompt_identifiers::UserId;

use super::access::KnowledgeLevel;
use super::document::{KnowledgeDocument, NewKnowledgeDocument};
use super::properties::PropertyValues;
use super::space::KnowledgeSpace;
use super::variant::{KnowledgeVariant, KnowledgeVariantWrite};

/// One document of the tree, titled in the language the tree was read in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeTreeEntry {
    pub document: KnowledgeDocument,
    pub title: String,
    pub lang: String,
    pub langs: Vec<String>,
    pub level: KnowledgeLevel,
}

/// A space and the documents of it the caller may read, parents first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeTreeSpace {
    pub space: KnowledgeSpace,
    pub level: Option<KnowledgeLevel>,
    pub documents: Vec<KnowledgeTreeEntry>,
}

/// Every space the caller reaches, each with its readable documents.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeTree {
    pub spaces: Vec<KnowledgeTreeSpace>,
}

/// One language of a document, without its body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeVariantSummary {
    pub lang: String,
    pub title: String,
    pub revision: i32,
    pub updated_by: Option<UserId>,
    pub updated_at: DateTime<Utc>,
}

/// A document as read: its node, the variant asked for and the others.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeDocumentRead {
    pub document: KnowledgeDocument,
    pub variant: KnowledgeVariant,
    pub variants: Vec<KnowledgeVariantSummary>,
    pub level: KnowledgeLevel,
}

/// A document to create with its first language variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeCreate {
    pub document: NewKnowledgeDocument,
    pub lang: String,
    pub variant: KnowledgeVariantWrite,
}

/// A write of one variant, refused when the variant moved past
/// `expected_revision`.
///
/// Without `expected_revision` the write is unconditional; `0` creates a
/// variant that must not exist yet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeSave {
    #[serde(default)]
    pub expected_revision: Option<i32>,
    pub variant: KnowledgeVariantWrite,
}

/// A save refused because the variant moved on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeRevisionConflict {
    pub expected: i32,
    pub current: i32,
}

/// A search as asked.
///
/// `spaces` narrows it (all readable spaces when empty), `lang` is the
/// language preferred when a document has several and `properties` keeps
/// documents whose typed properties hold these values.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeSearchQuery {
    pub query: String,
    #[serde(default)]
    pub spaces: Vec<KnowledgeSpaceId>,
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default)]
    pub properties: PropertyValues,
    #[serde(default)]
    pub limit: Option<u32>,
}

/// A marked run of a snippet, in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeHighlight {
    pub start: usize,
    pub len: usize,
}

/// The window of a passage shown under a result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeSnippet {
    pub text: String,
    pub highlights: Vec<KnowledgeHighlight>,
    pub cut_before: bool,
    pub cut_after: bool,
}

/// One search result: a passage of a document variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeSearchHit {
    pub document: KnowledgeDocumentId,
    pub space: KnowledgeSpaceId,
    pub lang: String,
    pub title: String,
    pub heading_path: Vec<String>,
    pub score: f64,
    pub snippet: KnowledgeSnippet,
}

/// Why a search ran on text alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "reason", content = "detail", rename_all = "snake_case")]
pub enum KnowledgeTextOnly {
    NoEmbedder,
    VectorsUnavailable,
    EmbeddingFailed(String),
}

/// Which arms a search ran.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum KnowledgeSearchMode {
    Hybrid,
    TextOnly { why: KnowledgeTextOnly },
}

/// The results of a search and the arms that made them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeSearchResults {
    pub hits: Vec<KnowledgeSearchHit>,
    pub mode: KnowledgeSearchMode,
}

/// A question to answer from the documents the caller may read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeQuestion {
    pub question: String,
    #[serde(default)]
    pub spaces: Vec<KnowledgeSpaceId>,
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default)]
    pub max_sources: Option<u32>,
}

/// One source an answer cites, by its number in the answer text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeCitation {
    pub number: u32,
    pub hit: KnowledgeSearchHit,
}

/// The outcome of a question: an answer with its citations, or none found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum KnowledgeAnswer {
    Answered {
        text: String,
        citations: Vec<KnowledgeCitation>,
        request_id: Option<String>,
    },
    NotFound {
        searched: Vec<KnowledgeSearchHit>,
    },
}

/// A file of a document.
///
/// `inline` says whether a page may show it in place (raster images only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeAssetView {
    pub id: KnowledgeAssetId,
    pub document: KnowledgeDocumentId,
    pub name: String,
    pub mimetype: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub inline: bool,
    pub created_by: UserId,
    pub created_at: DateTime<Utc>,
}

/// The files of one document.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeAssetList {
    pub assets: Vec<KnowledgeAssetView>,
}

/// An upload's file, and whether the same bytes were already attached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeAssetUploaded {
    pub asset: KnowledgeAssetView,
    pub deduplicated: bool,
}

/// What an access read or a grant change is about: a space or a document.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum KnowledgeTarget {
    Space(KnowledgeSpaceId),
    Document(KnowledgeDocumentId),
}

/// Someone access can be given to, as the access dialog lists them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgePerson {
    pub id: UserId,
    pub name: String,
    pub email: Option<String>,
}

/// Whether the vector arm of the index is usable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum KnowledgeVectorState {
    Available,
    ExtensionMissing,
    NoEmbedder,
}

/// The figures of the admin console's knowledge page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeConsole {
    pub spaces: i64,
    pub documents: i64,
    pub variants: i64,
    pub chunks: i64,
    pub assets: i64,
    pub pending_index: i64,
    pub failed_index: i64,
    pub vectors: KnowledgeVectorState,
    pub last_indexed_at: Option<DateTime<Utc>>,
}

/// A reindex the admin asked for, and how many variants it queued.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeReindexQueued {
    pub queued: i64,
}
