//! [`KnowledgeApi`] over HTTP: one route per call.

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
use reqwest::Method;

use super::{
    KnowledgeApi, KnowledgeClient, KnowledgeClientResult, KnowledgeDownload,
    KnowledgeDownloadStream,
};
use crate::paths::{
    ANSWER, ASSET, ASSET_ID, ASSET_STREAM, CONSOLE, DOCUMENT, DOCUMENT_ACCESS, DOCUMENT_ASSETS,
    DOCUMENT_ID, DOCUMENT_INHERIT, DOCUMENT_MOVE, DOCUMENT_RESTORE, DOCUMENT_REVISIONS,
    DOCUMENT_TRASH, DOCUMENT_VARIANT, DOCUMENT_VARIANTS, DOCUMENTS, LANG, LIMIT, NAME, PEOPLE,
    QUERY, REINDEX, SEARCH, SPACE, SPACE_ACCESS, SPACE_ID, SPACES, TREE,
};

fn lang_query(lang: Option<&str>) -> Vec<(&'static str, &str)> {
    lang.map(|lang| (LANG, lang)).into_iter().collect()
}

impl KnowledgeClient {
    fn document_url(&self, route: &str, document: &KnowledgeDocumentId) -> url::Url {
        self.url(route, &[(DOCUMENT_ID, document.as_str())])
    }

    fn access_url(&self, target: &KnowledgeTarget) -> url::Url {
        match target {
            KnowledgeTarget::Space(space) => self.url(SPACE_ACCESS, &[(SPACE_ID, space.as_str())]),
            KnowledgeTarget::Document(document) => self.document_url(DOCUMENT_ACCESS, document),
        }
    }
}

#[async_trait]
impl KnowledgeApi for KnowledgeClient {
    async fn tree(&self, lang: Option<&str>) -> KnowledgeClientResult<KnowledgeTree> {
        let url = self.url(TREE, &[]);
        self.call(self.request(Method::GET, url).query(&lang_query(lang)))
            .await
    }

    async fn create_space(
        &self,
        space: &NewKnowledgeSpace,
    ) -> KnowledgeClientResult<KnowledgeSpace> {
        let url = self.url(SPACES, &[]);
        self.call(self.request(Method::POST, url).json(space)).await
    }

    async fn edit_space(
        &self,
        space: &KnowledgeSpaceId,
        edit: &KnowledgeSpaceEdit,
    ) -> KnowledgeClientResult<KnowledgeSpace> {
        let url = self.url(SPACE, &[(SPACE_ID, space.as_str())]);
        self.call(self.request(Method::PUT, url).json(edit)).await
    }

    async fn create_document(
        &self,
        create: &KnowledgeCreate,
    ) -> KnowledgeClientResult<KnowledgeDocumentRead> {
        let url = self.url(DOCUMENTS, &[]);
        self.call(self.request(Method::POST, url).json(create))
            .await
    }

    async fn read_document(
        &self,
        document: &KnowledgeDocumentId,
        lang: Option<&str>,
    ) -> KnowledgeClientResult<KnowledgeDocumentRead> {
        let url = self.document_url(DOCUMENT, document);
        self.call(self.request(Method::GET, url).query(&lang_query(lang)))
            .await
    }

    async fn list_variants(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<Vec<KnowledgeVariantSummary>> {
        let url = self.document_url(DOCUMENT_VARIANTS, document);
        self.call(self.request(Method::GET, url)).await
    }

    async fn save_variant(
        &self,
        document: &KnowledgeDocumentId,
        lang: &str,
        save: &KnowledgeSave,
    ) -> KnowledgeClientResult<KnowledgeVariant> {
        let url = self.url(
            DOCUMENT_VARIANT,
            &[(DOCUMENT_ID, document.as_str()), (LANG, lang)],
        );
        self.call(self.request(Method::PUT, url).json(save)).await
    }

    async fn list_revisions(
        &self,
        document: &KnowledgeDocumentId,
        lang: &str,
    ) -> KnowledgeClientResult<Vec<KnowledgeRevision>> {
        let params = [(DOCUMENT_ID, document.as_str()), (LANG, lang)];
        let url = self.url(DOCUMENT_REVISIONS, &params);
        self.call(self.request(Method::GET, url)).await
    }

    async fn move_document(
        &self,
        document: &KnowledgeDocumentId,
        to: &KnowledgeDocumentMove,
    ) -> KnowledgeClientResult<KnowledgeDocument> {
        let url = self.document_url(DOCUMENT_MOVE, document);
        self.call(self.request(Method::POST, url).json(to)).await
    }

    async fn trash_document(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<KnowledgeDocument> {
        let url = self.document_url(DOCUMENT_TRASH, document);
        self.call(self.request(Method::POST, url)).await
    }

    async fn restore_document(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<KnowledgeDocument> {
        let url = self.document_url(DOCUMENT_RESTORE, document);
        self.call(self.request(Method::POST, url)).await
    }

    async fn access(
        &self,
        target: &KnowledgeTarget,
    ) -> KnowledgeClientResult<KnowledgeAccessPanel> {
        let url = self.access_url(target);
        self.call(self.request(Method::GET, url)).await
    }

    async fn set_grants(
        &self,
        target: &KnowledgeTarget,
        grants: &[KnowledgeGrantChange],
    ) -> KnowledgeClientResult<KnowledgeAccessPanel> {
        let url = self.access_url(target);
        self.call(self.request(Method::PUT, url).json(grants)).await
    }

    async fn set_inherit(
        &self,
        document: &KnowledgeDocumentId,
        change: KnowledgeInheritChange,
    ) -> KnowledgeClientResult<KnowledgeAccessPanel> {
        let url = self.document_url(DOCUMENT_INHERIT, document);
        self.call(self.request(Method::PUT, url).json(&change))
            .await
    }

    async fn people(
        &self,
        query: &str,
        limit: Option<u32>,
    ) -> KnowledgeClientResult<Vec<KnowledgePerson>> {
        let url = self.url(PEOPLE, &[]);
        let limit = limit.map(|limit| limit.to_string());
        let mut pairs = vec![(QUERY, query)];
        pairs.extend(limit.as_deref().map(|limit| (LIMIT, limit)));
        self.call(self.request(Method::GET, url).query(&pairs))
            .await
    }

    async fn search(
        &self,
        query: &KnowledgeSearchQuery,
    ) -> KnowledgeClientResult<KnowledgeSearchResults> {
        let url = self.url(SEARCH, &[]);
        self.call(self.request(Method::POST, url).json(query)).await
    }

    async fn answer(&self, question: &KnowledgeQuestion) -> KnowledgeClientResult<KnowledgeAnswer> {
        let url = self.url(ANSWER, &[]);
        self.call(self.request(Method::POST, url).json(question))
            .await
    }

    async fn list_assets(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<KnowledgeAssetList> {
        let url = self.document_url(DOCUMENT_ASSETS, document);
        self.call(self.request(Method::GET, url)).await
    }

    async fn upload_asset(
        &self,
        document: &KnowledgeDocumentId,
        name: &str,
        bytes: Vec<u8>,
    ) -> KnowledgeClientResult<KnowledgeAssetUploaded> {
        let url = self.document_url(DOCUMENT_ASSETS, document);
        let request = self
            .request(Method::POST, url)
            .query(&[(NAME, name)])
            .body(bytes);
        self.call(request).await
    }

    async fn download_asset(
        &self,
        asset: &KnowledgeAssetId,
    ) -> KnowledgeClientResult<KnowledgeDownload> {
        let url = self.url(ASSET, &[(ASSET_ID, asset.as_str())]);
        self.download(self.request(Method::GET, url)).await
    }

    async fn download_asset_stream(
        &self,
        asset: &KnowledgeAssetId,
    ) -> KnowledgeClientResult<KnowledgeDownloadStream> {
        let url = self.url(ASSET_STREAM, &[(ASSET_ID, asset.as_str())]);
        self.download_stream(self.request(Method::GET, url)).await
    }

    async fn console(&self) -> KnowledgeClientResult<KnowledgeConsole> {
        let url = self.admin_url(CONSOLE);
        self.call(self.request(Method::GET, url)).await
    }

    async fn reindex(&self) -> KnowledgeClientResult<KnowledgeReindexQueued> {
        let url = self.admin_url(REINDEX);
        self.call(self.request(Method::POST, url)).await
    }
}
