//! [`KnowledgeApi`] in memory.

use crate::exchange::{
    KnowledgeAnswer, KnowledgeAssetList, KnowledgeAssetUploaded, KnowledgeConsole, KnowledgeCreate,
    KnowledgeDocumentRead, KnowledgePerson, KnowledgeQuestion, KnowledgeReindexQueued,
    KnowledgeSave, KnowledgeSearchQuery, KnowledgeSearchResults, KnowledgeTarget, KnowledgeTree,
    KnowledgeVariantSummary, KnowledgeVectorState,
};
use crate::ids::{KnowledgeAssetId, KnowledgeDocumentId, KnowledgeSpaceId};
use crate::{
    KnowledgeAccessPanel, KnowledgeDocument, KnowledgeDocumentMove, KnowledgeGrantChange,
    KnowledgeInheritChange, KnowledgeLevel, KnowledgeRevision, KnowledgeSpace, KnowledgeSpaceEdit,
    KnowledgeVariant, NewKnowledgeSpace,
};
use async_trait::async_trait;
use chrono::Utc;

use super::ops::{count, relocate};
use super::{FakeKnowledge, invalid, not_found, search};
use crate::client::{KnowledgeApi, KnowledgeClientResult, KnowledgeDownload};

const READ: KnowledgeLevel = KnowledgeLevel::Read;
const WRITE: KnowledgeLevel = KnowledgeLevel::Write;
const MANAGE: KnowledgeLevel = KnowledgeLevel::Manage;

#[async_trait]
impl KnowledgeApi for FakeKnowledge {
    async fn tree(&self, lang: Option<&str>) -> KnowledgeClientResult<KnowledgeTree> {
        self.with("tree", READ, |store, level| Ok(store.tree(lang, level)))
    }

    async fn create_space(
        &self,
        space: &NewKnowledgeSpace,
    ) -> KnowledgeClientResult<KnowledgeSpace> {
        space.check()?;
        self.with("create_space", WRITE, |store, _| {
            Ok(self.new_space(store, space))
        })
    }

    async fn edit_space(
        &self,
        space: &KnowledgeSpaceId,
        edit: &KnowledgeSpaceEdit,
    ) -> KnowledgeClientResult<KnowledgeSpace> {
        self.with("edit_space", MANAGE, |store, _| {
            let found = store
                .spaces
                .iter_mut()
                .find(|s| &s.id == space)
                .ok_or_else(not_found)?;
            found.name.clone_from(&edit.name);
            found.properties = edit.properties.clone();
            found.updated_at = Utc::now();
            Ok(found.clone())
        })
    }

    async fn create_document(
        &self,
        create: &KnowledgeCreate,
    ) -> KnowledgeClientResult<KnowledgeDocumentRead> {
        create.variant.check()?;
        self.with("create_document", WRITE, |store, level| {
            let id = self.new_document(store, create)?;
            store.read(&id, Some(&create.lang), level)
        })
    }

    async fn read_document(
        &self,
        document: &KnowledgeDocumentId,
        lang: Option<&str>,
    ) -> KnowledgeClientResult<KnowledgeDocumentRead> {
        self.with("read_document", READ, |store, level| {
            store.read(document, lang, level)
        })
    }

    async fn list_variants(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<Vec<KnowledgeVariantSummary>> {
        self.with("list_variants", READ, |store, _| {
            store.document(document)?;
            Ok(store.summaries(document))
        })
    }

    async fn save_variant(
        &self,
        document: &KnowledgeDocumentId,
        lang: &str,
        save: &KnowledgeSave,
    ) -> KnowledgeClientResult<KnowledgeVariant> {
        save.variant.check()?;
        self.with("save_variant", WRITE, |store, _| {
            store.save(self.user(), document, lang, save)
        })
    }

    async fn list_revisions(
        &self,
        document: &KnowledgeDocumentId,
        lang: &str,
    ) -> KnowledgeClientResult<Vec<KnowledgeRevision>> {
        self.with("list_revisions", READ, |store, _| {
            store.document(document)?;
            let mut revisions: Vec<_> = store
                .revisions
                .iter()
                .filter(|r| &r.document == document && r.lang == lang)
                .cloned()
                .collect();
            revisions.sort_by_key(|r| std::cmp::Reverse(r.number));
            Ok(revisions)
        })
    }

    async fn move_document(
        &self,
        document: &KnowledgeDocumentId,
        to: &KnowledgeDocumentMove,
    ) -> KnowledgeClientResult<KnowledgeDocument> {
        self.with("move_document", WRITE, |store, _| {
            relocate(store, document, to)
        })
    }

    async fn trash_document(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<KnowledgeDocument> {
        self.mark("trash_document", document, true)
    }

    async fn restore_document(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<KnowledgeDocument> {
        self.mark("restore_document", document, false)
    }

    async fn access(
        &self,
        target: &KnowledgeTarget,
    ) -> KnowledgeClientResult<KnowledgeAccessPanel> {
        self.with("access", READ, |store, level| store.panel(target, level))
    }

    async fn set_grants(
        &self,
        target: &KnowledgeTarget,
        grants: &[KnowledgeGrantChange],
    ) -> KnowledgeClientResult<KnowledgeAccessPanel> {
        grants.iter().try_for_each(|g| g.subject.check())?;
        self.with("set_grants", MANAGE, |store, level| {
            store.replace_grants(target, grants)?;
            store.panel(target, level)
        })
    }

    async fn set_inherit(
        &self,
        document: &KnowledgeDocumentId,
        change: KnowledgeInheritChange,
    ) -> KnowledgeClientResult<KnowledgeAccessPanel> {
        self.with("set_inherit", MANAGE, |store, level| {
            store.document_mut(document)?.inherit_access = change.inherit;
            store.panel(&KnowledgeTarget::Document(document.clone()), level)
        })
    }

    async fn people(
        &self,
        query: &str,
        limit: Option<u32>,
    ) -> KnowledgeClientResult<Vec<KnowledgePerson>> {
        let wanted = query.to_lowercase();
        let limit = limit
            .and_then(|l| usize::try_from(l).ok())
            .unwrap_or(usize::MAX);
        self.with("people", READ, |store, _| {
            Ok(store
                .people
                .iter()
                .filter(|p| {
                    p.name.to_lowercase().contains(&wanted)
                        || p.email.as_deref().is_some_and(|e| e.contains(&wanted))
                })
                .take(limit)
                .cloned()
                .collect())
        })
    }

    async fn search(
        &self,
        query: &KnowledgeSearchQuery,
    ) -> KnowledgeClientResult<KnowledgeSearchResults> {
        if query.query.trim().is_empty() {
            return Err(invalid("empty_query", "the query is empty"));
        }
        self.with("search", READ, |store, _| Ok(search::search(store, query)))
    }

    async fn answer(&self, question: &KnowledgeQuestion) -> KnowledgeClientResult<KnowledgeAnswer> {
        if question.question.trim().is_empty() {
            return Err(invalid("empty_query", "the query is empty"));
        }
        let query = KnowledgeSearchQuery {
            query: question.question.clone(),
            spaces: question.spaces.clone(),
            lang: question.lang.clone(),
            limit: question.max_sources,
            ..KnowledgeSearchQuery::default()
        };
        self.with("answer", READ, |store, _| {
            Ok(search::answer(search::search(store, &query)))
        })
    }

    async fn list_assets(
        &self,
        document: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<KnowledgeAssetList> {
        self.with("list_assets", READ, |store, _| {
            store.document(document)?;
            let assets = store
                .assets
                .iter()
                .filter(|(a, _)| &a.document == document)
                .map(|(a, _)| a.clone())
                .collect();
            Ok(KnowledgeAssetList { assets })
        })
    }

    async fn upload_asset(
        &self,
        document: &KnowledgeDocumentId,
        name: &str,
        bytes: Vec<u8>,
    ) -> KnowledgeClientResult<KnowledgeAssetUploaded> {
        if bytes.is_empty() || name.trim().is_empty() {
            return Err(invalid("asset_refused", "the file or its name is empty"));
        }
        self.with("upload_asset", WRITE, |store, _| {
            self.new_asset(store, document, name, bytes)
        })
    }

    async fn download_asset(
        &self,
        asset: &KnowledgeAssetId,
    ) -> KnowledgeClientResult<KnowledgeDownload> {
        self.with("download_asset", READ, |store, _| {
            let (view, bytes) = store
                .assets
                .iter()
                .find(|(a, _)| &a.id == asset)
                .ok_or_else(not_found)?;
            Ok(KnowledgeDownload {
                mimetype: view.mimetype.clone(),
                bytes: bytes.clone(),
            })
        })
    }

    async fn console(&self) -> KnowledgeClientResult<KnowledgeConsole> {
        self.with("console", MANAGE, |store, _| {
            Ok(KnowledgeConsole {
                spaces: count(store.spaces.len()),
                documents: count(store.documents.len()),
                variants: count(store.variants.len()),
                chunks: 0,
                assets: count(store.assets.len()),
                pending_index: 0,
                failed_index: 0,
                vectors: KnowledgeVectorState::NoEmbedder,
                last_indexed_at: None,
            })
        })
    }

    async fn reindex(&self) -> KnowledgeClientResult<KnowledgeReindexQueued> {
        self.with("reindex", MANAGE, |store, _| {
            Ok(KnowledgeReindexQueued {
                queued: count(store.variants.len()),
            })
        })
    }
}
