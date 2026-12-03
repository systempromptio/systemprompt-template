//! The typed knowledge client the desktop and phone call.
//!
//! [`KnowledgeApi`] is every knowledge route as one call each, as the
//! signed-in account. [`KnowledgeClient`] calls an instance over HTTP with
//! the account's bearer token; [`fake::FakeKnowledge`] answers in memory, the
//! same refusals included, for view and host tests. Nothing here links a
//! server crate. Answers do not stream: the route answers once, with the
//! answer and its citations. A file downloads whole
//! ([`KnowledgeApi::download_asset`]) or as it arrives
//! ([`KnowledgeApi::download_asset_stream`]); the console and the reindex go
//! to the kernel's admin base.

mod error;
pub mod fake;
mod http;
mod routes;

use crate::exchange::{
    KnowledgeAnswer, KnowledgeAssetList, KnowledgeAssetUploaded, KnowledgeConsole, KnowledgeCreate,
    KnowledgeDocumentRead, KnowledgePerson, KnowledgeQuestion, KnowledgeReindexQueued,
    KnowledgeSave, KnowledgeSearchQuery, KnowledgeSearchResults, KnowledgeTarget, KnowledgeTree,
    KnowledgeVariantSummary,
};
use crate::ids::{KnowledgeAssetId, KnowledgeDocumentId, KnowledgeSpaceId};
use crate::{
    KnowledgeAccessPanel, KnowledgeDocument, KnowledgeDocumentMove, KnowledgeGrantChange,
    KnowledgeInheritChange, KnowledgeRevision, KnowledgeSpace, KnowledgeSpaceEdit,
    KnowledgeVariant, NewKnowledgeSpace,
};
use async_trait::async_trait;

pub use error::{KnowledgeClientError, KnowledgeClientResult};

/// A knowledge client as the hosts hold it: the HTTP one or the fake.
pub type SharedKnowledgeApi = std::sync::Arc<dyn KnowledgeApi>;
pub use http::{KnowledgeClient, refusal};

/// A file as downloaded: its type and bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeDownload {
    pub mimetype: String,
    pub bytes: Vec<u8>,
}

/// A downloaded file's bytes as they arrive.
pub type KnowledgeChunks =
    std::pin::Pin<Box<dyn futures_util::Stream<Item = KnowledgeClientResult<bytes::Bytes>> + Send>>;

/// A file as it downloads: its type, its size when the server says it, and its
/// bytes as they arrive.
pub struct KnowledgeDownloadStream {
    pub mimetype: String,
    pub size: Option<u64>,
    pub body: KnowledgeChunks,
}

impl std::fmt::Debug for KnowledgeDownloadStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KnowledgeDownloadStream")
            .field("mimetype", &self.mimetype)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl KnowledgeDownloadStream {
    #[must_use]
    pub fn whole(download: KnowledgeDownload) -> Self {
        let size = Some(download.bytes.len() as u64);
        let chunk: KnowledgeClientResult<bytes::Bytes> = Ok(bytes::Bytes::from(download.bytes));
        Self {
            mimetype: download.mimetype,
            size,
            body: Box::pin(futures_util::stream::iter([chunk])),
        }
    }
}

/// Every knowledge route as the signed-in account; held as `dyn` by the hosts,
/// hence `#[async_trait]`.
#[async_trait]
pub trait KnowledgeApi: Send + Sync + std::fmt::Debug {
    async fn tree(&self, lang: Option<&str>) -> KnowledgeClientResult<KnowledgeTree>;

    async fn create_space(
        &self,
        space: &NewKnowledgeSpace,
    ) -> KnowledgeClientResult<KnowledgeSpace>;

    async fn edit_space(
        &self,
        space: &KnowledgeSpaceId,
        edit: &KnowledgeSpaceEdit,
    ) -> KnowledgeClientResult<KnowledgeSpace>;

    async fn create_document(
        &self,
        create: &KnowledgeCreate,
    ) -> KnowledgeClientResult<KnowledgeDocumentRead>;

    async fn read_document(
        &self,
        document: &KnowledgeDocumentId,
        lang: Option<&str>,
    ) -> KnowledgeClientResult<KnowledgeDocumentRead>;

    async fn list_variants(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<Vec<KnowledgeVariantSummary>>;

    async fn save_variant(
        &self,
        document: &KnowledgeDocumentId,
        lang: &str,
        save: &KnowledgeSave,
    ) -> KnowledgeClientResult<KnowledgeVariant>;

    async fn list_revisions(
        &self,
        document: &KnowledgeDocumentId,
        lang: &str,
    ) -> KnowledgeClientResult<Vec<KnowledgeRevision>>;

    async fn move_document(
        &self,
        document: &KnowledgeDocumentId,
        to: &KnowledgeDocumentMove,
    ) -> KnowledgeClientResult<KnowledgeDocument>;

    async fn trash_document(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<KnowledgeDocument>;

    async fn restore_document(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<KnowledgeDocument>;

    async fn access(&self, target: &KnowledgeTarget)
    -> KnowledgeClientResult<KnowledgeAccessPanel>;

    async fn set_grants(
        &self,
        target: &KnowledgeTarget,
        grants: &[KnowledgeGrantChange],
    ) -> KnowledgeClientResult<KnowledgeAccessPanel>;

    async fn set_inherit(
        &self,
        document: &KnowledgeDocumentId,
        change: KnowledgeInheritChange,
    ) -> KnowledgeClientResult<KnowledgeAccessPanel>;

    async fn people(
        &self,
        query: &str,
        limit: Option<u32>,
    ) -> KnowledgeClientResult<Vec<KnowledgePerson>>;

    async fn search(
        &self,
        query: &KnowledgeSearchQuery,
    ) -> KnowledgeClientResult<KnowledgeSearchResults>;

    async fn answer(&self, question: &KnowledgeQuestion) -> KnowledgeClientResult<KnowledgeAnswer>;

    async fn list_assets(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<KnowledgeAssetList>;

    async fn upload_asset(
        &self,
        document: &KnowledgeDocumentId,
        name: &str,
        bytes: Vec<u8>,
    ) -> KnowledgeClientResult<KnowledgeAssetUploaded>;

    async fn download_asset(
        &self,
        asset: &KnowledgeAssetId,
    ) -> KnowledgeClientResult<KnowledgeDownload>;

    async fn download_asset_stream(
        &self,
        asset: &KnowledgeAssetId,
    ) -> KnowledgeClientResult<KnowledgeDownloadStream> {
        Ok(KnowledgeDownloadStream::whole(
            self.download_asset(asset).await?,
        ))
    }

    async fn console(&self) -> KnowledgeClientResult<KnowledgeConsole>;

    async fn reindex(&self) -> KnowledgeClientResult<KnowledgeReindexQueued>;
}
