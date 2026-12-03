//! The writes of [`super::FakeKnowledge`] that build new rows.

use crate::exchange::{KnowledgeAssetUploaded, KnowledgeAssetView, KnowledgeCreate};
use crate::ids::{KnowledgeAssetId, KnowledgeDocumentId, KnowledgeSpaceId};
use crate::{
    KnowledgeDocument, KnowledgeDocumentMove, KnowledgeLevel, KnowledgeSpace, NewKnowledgeSpace,
};
use chrono::Utc;

use super::store::{FakeStore, revision_of, written};
use super::{FakeKnowledge, invalid};
use crate::client::KnowledgeClientResult;

const WRITE: KnowledgeLevel = KnowledgeLevel::Write;

pub(super) fn count(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

impl FakeKnowledge {
    pub(super) fn new_space(
        &self,
        store: &mut FakeStore,
        space: &NewKnowledgeSpace,
    ) -> KnowledgeSpace {
        let now = Utc::now();
        let created = KnowledgeSpace {
            id: KnowledgeSpaceId::generate(),
            slug: space.slug.clone(),
            name: space.name.clone(),
            default_lang: space.default_lang.clone(),
            langs: space.langs.clone(),
            properties: space.properties.clone(),
            created_by: Some(self.user().clone()),
            created_at: now,
            updated_at: now,
        };
        store.spaces.push(created.clone());
        created
    }

    pub(super) fn new_asset(
        &self,
        store: &mut FakeStore,
        document: &KnowledgeDocumentId,
        name: &str,
        bytes: Vec<u8>,
    ) -> KnowledgeClientResult<KnowledgeAssetUploaded> {
        store.document(document)?;
        let asset = KnowledgeAssetView {
            id: KnowledgeAssetId::generate(),
            document: document.clone(),
            name: name.to_owned(),
            mimetype: "application/octet-stream".to_owned(),
            size_bytes: count(bytes.len()),
            sha256: format!("{:064x}", bytes.len()),
            inline: false,
            created_by: self.user().clone(),
            created_at: Utc::now(),
        };
        store.assets.push((asset.clone(), bytes));
        Ok(KnowledgeAssetUploaded {
            asset,
            deduplicated: false,
        })
    }

    pub(super) fn new_document(
        &self,
        store: &mut FakeStore,
        create: &KnowledgeCreate,
    ) -> KnowledgeClientResult<KnowledgeDocumentId> {
        let new = &create.document;
        store.space(&new.space)?;
        let siblings = store
            .documents
            .iter()
            .filter(|d| d.space == new.space && d.parent == new.parent)
            .count();
        let now = Utc::now();
        let document = KnowledgeDocument {
            id: KnowledgeDocumentId::generate(),
            space: new.space.clone(),
            parent: new.parent.clone(),
            position: new
                .position
                .unwrap_or_else(|| i32::try_from(siblings).unwrap_or(i32::MAX)),
            slug: new.slug.clone(),
            icon: new.icon.clone(),
            rag_mode: new.rag_mode,
            inherit_access: true,
            created_by: Some(self.user().clone()),
            created_at: now,
            updated_at: now,
            trashed_at: None,
        };
        let variant = written(self.user(), &document.id, &create.lang, &create.variant, 1)?;
        store.revisions.push(revision_of(&variant));
        store.variants.push(variant);
        let id = document.id.clone();
        store.documents.push(document);
        Ok(id)
    }

    pub(super) fn mark(
        &self,
        call: &'static str,
        document: &KnowledgeDocumentId,
        trashed: bool,
    ) -> KnowledgeClientResult<KnowledgeDocument> {
        self.with(call, WRITE, |store, _| {
            let doc = store.document_mut(document)?;
            doc.trashed_at = trashed.then(Utc::now);
            Ok(doc.clone())
        })
    }
}

pub(super) fn relocate(
    store: &mut FakeStore,
    document: &KnowledgeDocumentId,
    to: &KnowledgeDocumentMove,
) -> KnowledgeClientResult<KnowledgeDocument> {
    if to.parent.as_ref() == Some(document) {
        return Err(invalid(
            "invalid_move",
            "a document may not move under itself",
        ));
    }
    let space = store.document(document)?.space.clone();
    if let Some(parent) = &to.parent
        && store.document(parent)?.space != space
    {
        return Err(invalid("invalid_move", "a document stays in its space"));
    }
    let moved = store.document_mut(document)?;
    moved.parent.clone_from(&to.parent);
    if let Some(position) = to.position {
        moved.position = position;
    }
    moved.updated_at = Utc::now();
    Ok(moved.clone())
}
