//! Enriches ingested documentation content with its learning block and, for
//! index and listing pages, the child pages beneath it.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use systemprompt::content::{Content, ContentRepository};
use systemprompt::extension::prelude::{ContentDataContext, ContentDataProvider};
use systemprompt::identifiers::ContentId;
use systemprompt::traits::ProviderError;
use systemprompt_web_content::EnrichmentRepository;

use super::error::DocsError;

const KIND_DOCS_INDEX: &str = "docs-index";
const KIND_DOCS_LIST: &str = "docs-list";
const SLUG_INDEX: &str = "index";

#[derive(Debug, Clone)]
pub struct DocsContentDataProvider {
    content: ContentRepository,
    enrichment: EnrichmentRepository,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ChildDoc {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub url: String,
}

impl DocsContentDataProvider {
    #[must_use]
    pub const fn new(content: ContentRepository, enrichment: EnrichmentRepository) -> Self {
        Self {
            content,
            enrichment,
        }
    }

    async fn children(&self, parent: &Content) -> Result<Vec<ChildDoc>, DocsError> {
        let siblings = self
            .content
            .list_by_source(&parent.source_id, &parent.locale)
            .await?;
        let mut children: Vec<ChildDoc> = siblings
            .into_iter()
            .filter(|doc| is_child(&parent.slug, &doc.slug))
            .map(|doc| ChildDoc {
                url: format!("/documentation/{}", doc.slug),
                slug: doc.slug,
                title: doc.title,
                description: doc.description,
            })
            .collect();
        children.sort_by(|a, b| a.title.cmp(&b.title));
        Ok(children)
    }

    async fn enrich(
        &self,
        content_id: &ContentId,
        // JSON: required by trait contract
        item: &mut serde_json::Value,
    ) -> Result<(), DocsError> {
        let content = self
            .content
            .find_by_id(content_id)
            .await?
            .ok_or_else(|| DocsError::ContentNotFound(content_id.clone()))?;
        let enrichment = self.enrichment.find(content_id).await?.unwrap_or_default();
        let Some(obj) = item.as_object_mut() else {
            return Ok(());
        };
        obj.insert(
            "after_reading_this".to_owned(),
            serde_json::to_value(enrichment.after_reading_this)?,
        );
        obj.insert(
            "related_playbooks".to_owned(),
            serde_json::to_value(enrichment.related_playbooks)?,
        );
        obj.insert(
            "related_code".to_owned(),
            serde_json::to_value(enrichment.related_code)?,
        );
        if content.kind == KIND_DOCS_INDEX || content.kind == KIND_DOCS_LIST {
            let children = self.children(&content).await?;
            obj.insert("children".to_owned(), serde_json::to_value(children)?);
        }
        Ok(())
    }
}

fn is_child(parent: &str, slug: &str) -> bool {
    if parent.is_empty() || parent == SLUG_INDEX {
        return !slug.is_empty() && slug != SLUG_INDEX && !slug.contains('/');
    }
    slug != parent
        && slug.starts_with(parent)
        && slug.matches('/').count() == parent.matches('/').count() + 1
}

#[async_trait]
impl ContentDataProvider for DocsContentDataProvider {
    fn provider_id(&self) -> &'static str {
        "docs-content-enricher"
    }

    fn applies_to_sources(&self) -> Vec<String> {
        vec!["documentation".to_owned()]
    }

    async fn enrich_content(
        &self,
        ctx: &ContentDataContext<'_>,
        // JSON: required by trait contract
        item: &mut serde_json::Value,
    ) -> Result<(), ProviderError> {
        self.enrich(&ContentId::new(ctx.content_id()), item)
            .await
            .map_err(|e| ProviderError::Internal(Box::new(e)))
    }
}
