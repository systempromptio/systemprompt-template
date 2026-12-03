//! Knowledge base identifiers.
//!
//! Spaces, documents, grants, files, upload slots and index chunks of the
//! knowledge base are UUID-backed and stored as text.

systemprompt_identifiers::define_id!(KnowledgeSpaceId, uuid);
systemprompt_identifiers::define_id!(KnowledgeDocumentId, uuid);
systemprompt_identifiers::define_id!(KnowledgeGrantId, uuid);
systemprompt_identifiers::define_id!(KnowledgeAssetId, uuid);
systemprompt_identifiers::define_id!(KnowledgeUploadId, uuid);
systemprompt_identifiers::define_id!(KnowledgeChunkId, uuid);
