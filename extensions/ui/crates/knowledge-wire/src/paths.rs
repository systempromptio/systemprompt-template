//! The knowledge route paths.
//!
//! Every user route is relative to [`KNOWLEDGE_BASE`], with `{name}` path
//! parameters, so the server mounts and the client fills the same strings.
//! The admin console routes ([`CONSOLE`], [`REINDEX`]) are relative to
//! [`ADMIN_KNOWLEDGE_BASE`], the subtree of the kernel's admin prefix
//! reserved for `knowledge-http`, behind the admin gate. A signed link
//! ([`SIGNED_ASSET`]) carries no token: its signature is its permission.

pub const KNOWLEDGE_BASE: &str = "/api/v1/knowledge";
pub const ADMIN_KNOWLEDGE_BASE: &str = "/api/v1/admin/knowledge";

pub const TREE: &str = "/tree";
pub const SPACES: &str = "/spaces";
pub const SPACE: &str = "/spaces/{space_id}";
pub const SPACE_ACCESS: &str = "/spaces/{space_id}/access";
pub const DOCUMENTS: &str = "/documents";
pub const DOCUMENT: &str = "/documents/{document_id}";
pub const DOCUMENT_VARIANTS: &str = "/documents/{document_id}/variants";
pub const DOCUMENT_VARIANT: &str = "/documents/{document_id}/variants/{lang}";
pub const DOCUMENT_REVISIONS: &str = "/documents/{document_id}/variants/{lang}/revisions";
pub const DOCUMENT_MOVE: &str = "/documents/{document_id}/move";
pub const DOCUMENT_TRASH: &str = "/documents/{document_id}/trash";
pub const DOCUMENT_RESTORE: &str = "/documents/{document_id}/restore";
pub const DOCUMENT_ACCESS: &str = "/documents/{document_id}/access";
pub const DOCUMENT_INHERIT: &str = "/documents/{document_id}/inherit";
pub const DOCUMENT_ASSETS: &str = "/documents/{document_id}/assets";
pub const ASSET: &str = "/assets/{asset_id}";
pub const ASSET_STREAM: &str = "/assets/{asset_id}/stream";
pub const SIGNED_ASSET: &str = "/assets/{asset_id}/signed";
pub const PEOPLE: &str = "/people";
pub const SEARCH: &str = "/search";
pub const ANSWER: &str = "/answer";

pub const CONSOLE: &str = "/console";
pub const REINDEX: &str = "/reindex";

pub const SPACE_ID: &str = "space_id";
pub const DOCUMENT_ID: &str = "document_id";
pub const ASSET_ID: &str = "asset_id";
pub const LANG: &str = "lang";
pub const NAME: &str = "name";
pub const QUERY: &str = "query";
pub const LIMIT: &str = "limit";
pub const EXPIRES: &str = "expires";
pub const SIGNATURE: &str = "sig";

pub const MAX_ASSET_BYTES: usize = 25 * 1024 * 1024;
