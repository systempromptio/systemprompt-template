//! The client-side contract of the knowledge extension.
//!
//! The spaces, documents, language variants, revisions, typed properties and
//! access grants of the knowledge base as the HTTP routes and the desktop and
//! phone clients exchange them, the identifiers they carry, the route paths,
//! and the typed client ([`client::KnowledgeApi`]) with its HTTP
//! implementation and its in-memory fake. Nothing here reaches a database.

pub mod access;
pub mod client;
pub mod document;
pub mod exchange;
pub mod ids;
pub mod input;
pub mod language;
pub mod paths;
pub mod properties;
pub mod space;
pub mod variant;

pub use access::{
    KnowledgeAccessEntry, KnowledgeAccessPanel, KnowledgeGrant, KnowledgeGrantChange,
    KnowledgeInheritChange, KnowledgeLevel, KnowledgeSubject, KnowledgeSubjectKind,
    KnowledgeSubjectLevel, KnowledgeTreeNode,
};
pub use document::{
    KnowledgeDocument, KnowledgeDocumentMove, NewKnowledgeDocument, RagMode, UnknownRagMode,
};
pub use input::{KnowledgeInputError, is_space_slug};
pub use language::is_language_code;
pub use properties::{
    PropertyDefinition, PropertyError, PropertyOption, PropertySchema, PropertyType, PropertyValue,
    PropertyValues,
};
pub use space::{KnowledgeSpace, KnowledgeSpaceEdit, NewKnowledgeSpace};
pub use variant::{
    KnowledgeFrontMatter, KnowledgeRevision, KnowledgeVariant, KnowledgeVariantWrite,
};

pub use ids::{
    KnowledgeAssetId, KnowledgeChunkId, KnowledgeDocumentId, KnowledgeGrantId, KnowledgeSpaceId,
    KnowledgeUploadId,
};
