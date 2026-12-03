//! The state of [`super::FakeKnowledge`] and the operations over it.

use crate::exchange::{
    KnowledgeAssetView, KnowledgeDocumentRead, KnowledgePerson, KnowledgeRevisionConflict,
    KnowledgeSave, KnowledgeTarget, KnowledgeTree, KnowledgeTreeEntry, KnowledgeTreeSpace,
    KnowledgeVariantSummary,
};
use crate::ids::{KnowledgeDocumentId, KnowledgeSpaceId};
use crate::{
    KnowledgeAccessEntry, KnowledgeAccessPanel, KnowledgeDocument, KnowledgeGrant,
    KnowledgeGrantChange, KnowledgeLevel, KnowledgeRevision, KnowledgeSpace, KnowledgeVariant,
    KnowledgeVariantWrite,
};
use chrono::Utc;
use systemprompt_identifiers::{ContentHash, UserId};

use super::not_found;
use crate::client::{KnowledgeClientError, KnowledgeClientResult};

/// Everything the fake holds.
#[derive(Debug, Clone, Default)]
pub struct FakeStore {
    pub spaces: Vec<KnowledgeSpace>,
    pub documents: Vec<KnowledgeDocument>,
    pub variants: Vec<KnowledgeVariant>,
    pub revisions: Vec<KnowledgeRevision>,
    pub grants: Vec<KnowledgeGrant>,
    pub assets: Vec<(KnowledgeAssetView, Vec<u8>)>,
    pub people: Vec<KnowledgePerson>,
}

impl FakeStore {
    pub(super) fn space(&self, id: &KnowledgeSpaceId) -> KnowledgeClientResult<&KnowledgeSpace> {
        self.spaces
            .iter()
            .find(|space| &space.id == id)
            .ok_or_else(not_found)
    }

    pub(super) fn document(
        &self,
        id: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<&KnowledgeDocument> {
        self.documents
            .iter()
            .find(|doc| &doc.id == id)
            .ok_or_else(not_found)
    }

    pub(super) fn document_mut(
        &mut self,
        id: &KnowledgeDocumentId,
    ) -> KnowledgeClientResult<&mut KnowledgeDocument> {
        self.documents
            .iter_mut()
            .find(|doc| &doc.id == id)
            .ok_or_else(not_found)
    }

    fn variants_of(&self, id: &KnowledgeDocumentId) -> impl Iterator<Item = &KnowledgeVariant> {
        self.variants
            .iter()
            .filter(move |variant| &variant.document == id)
    }

    pub(super) fn summaries(&self, id: &KnowledgeDocumentId) -> Vec<KnowledgeVariantSummary> {
        self.variants_of(id)
            .map(|variant| KnowledgeVariantSummary {
                lang: variant.lang.clone(),
                title: variant.title.clone(),
                revision: variant.revision,
                updated_by: variant.updated_by.clone(),
                updated_at: variant.updated_at,
            })
            .collect()
    }

    fn pick(&self, document: &KnowledgeDocument, lang: Option<&str>) -> Option<&KnowledgeVariant> {
        let default = self
            .spaces
            .iter()
            .find(|space| space.id == document.space)
            .map(|space| space.default_lang.clone());
        let variants: Vec<&KnowledgeVariant> = self.variants_of(&document.id).collect();
        let wanted = lang.map(str::to_owned).or(default);
        variants
            .iter()
            .find(|variant| Some(&variant.lang) == wanted.as_ref())
            .or_else(|| variants.first())
            .copied()
    }

    pub(super) fn read(
        &self,
        id: &KnowledgeDocumentId,
        lang: Option<&str>,
        level: KnowledgeLevel,
    ) -> KnowledgeClientResult<KnowledgeDocumentRead> {
        let document = self.document(id)?;
        let variant = self.pick(document, lang).ok_or_else(not_found)?;
        Ok(KnowledgeDocumentRead {
            document: document.clone(),
            variant: variant.clone(),
            variants: self.summaries(id),
            level,
        })
    }

    pub(super) fn tree(&self, lang: Option<&str>, level: KnowledgeLevel) -> KnowledgeTree {
        let spaces = self
            .spaces
            .iter()
            .map(|space| KnowledgeTreeSpace {
                space: space.clone(),
                level: Some(level),
                documents: self
                    .documents
                    .iter()
                    .filter(|doc| doc.space == space.id && doc.trashed_at.is_none())
                    .filter_map(|doc| {
                        let variant = self.pick(doc, lang)?;
                        Some(KnowledgeTreeEntry {
                            document: doc.clone(),
                            title: variant.title.clone(),
                            lang: variant.lang.clone(),
                            langs: self.variants_of(&doc.id).map(|v| v.lang.clone()).collect(),
                            level,
                        })
                    })
                    .collect(),
            })
            .collect();
        KnowledgeTree { spaces }
    }

    pub(super) fn save(
        &mut self,
        user: &UserId,
        id: &KnowledgeDocumentId,
        lang: &str,
        save: &KnowledgeSave,
    ) -> KnowledgeClientResult<KnowledgeVariant> {
        self.document(id)?;
        let current = self
            .variants_of(id)
            .find(|v| v.lang == lang)
            .map_or(0, |v| v.revision);
        if let Some(expected) = save
            .expected_revision
            .filter(|expected| *expected != current)
        {
            return Err(KnowledgeClientError::RevisionConflict(
                KnowledgeRevisionConflict { expected, current },
            ));
        }
        let variant = written(user, id, lang, &save.variant, current + 1)?;
        self.variants
            .retain(|v| !(&v.document == id && v.lang == lang));
        self.variants.push(variant.clone());
        self.revisions.push(revision_of(&variant));
        Ok(variant)
    }

    pub(super) fn panel(
        &self,
        target: &KnowledgeTarget,
        level: KnowledgeLevel,
    ) -> KnowledgeClientResult<KnowledgeAccessPanel> {
        let (space, document, inherit_access) = match target {
            KnowledgeTarget::Space(space) => (self.space(space)?.id.clone(), None, true),
            KnowledgeTarget::Document(id) => {
                let doc = self.document(id)?;
                (doc.space.clone(), Some(doc.id.clone()), doc.inherit_access)
            },
        };
        let own: Vec<KnowledgeGrant> = self
            .grants
            .iter()
            .filter(|grant| grant.space == space && grant.document == document)
            .cloned()
            .collect();
        let effective = document
            .as_ref()
            .map(|doc| {
                own.iter()
                    .map(|grant| KnowledgeAccessEntry {
                        document: doc.clone(),
                        subject: grant.subject.clone(),
                        level: grant.level,
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(KnowledgeAccessPanel {
            space,
            document,
            inherit_access,
            own,
            inherited: Vec::new(),
            effective,
            caller_level: Some(level),
        })
    }

    pub(super) fn replace_grants(
        &mut self,
        target: &KnowledgeTarget,
        grants: &[KnowledgeGrantChange],
    ) -> KnowledgeClientResult<()> {
        let (space, document) = match target {
            KnowledgeTarget::Space(space) => (self.space(space)?.id.clone(), None),
            KnowledgeTarget::Document(id) => {
                let doc = self.document(id)?;
                (doc.space.clone(), Some(doc.id.clone()))
            },
        };
        self.grants
            .retain(|grant| !(grant.space == space && grant.document == document));
        self.grants
            .extend(grants.iter().map(|change| KnowledgeGrant {
                space: space.clone(),
                document: document.clone(),
                subject: change.subject.clone(),
                level: change.level,
            }));
        Ok(())
    }
}

pub(super) fn written(
    user: &UserId,
    id: &KnowledgeDocumentId,
    lang: &str,
    write: &KnowledgeVariantWrite,
    revision: i32,
) -> KnowledgeClientResult<KnowledgeVariant> {
    let now = Utc::now();
    let content_hash = ContentHash::try_new(format!("{revision:064x}"))?;
    Ok(KnowledgeVariant {
        document: id.clone(),
        lang: lang.to_owned(),
        title: write.title.clone(),
        description: write.description.clone(),
        body: write.body.clone(),
        front_matter: write.front_matter.clone(),
        properties: write.properties.clone(),
        content_hash,
        revision,
        updated_by: Some(user.clone()),
        created_at: now,
        updated_at: now,
    })
}

pub(super) fn revision_of(variant: &KnowledgeVariant) -> KnowledgeRevision {
    KnowledgeRevision {
        document: variant.document.clone(),
        lang: variant.lang.clone(),
        number: variant.revision,
        title: variant.title.clone(),
        description: variant.description.clone(),
        body: variant.body.clone(),
        front_matter: variant.front_matter.clone(),
        properties: variant.properties.clone(),
        content_hash: variant.content_hash.clone(),
        author: variant.updated_by.clone(),
        created_at: variant.updated_at,
    }
}
