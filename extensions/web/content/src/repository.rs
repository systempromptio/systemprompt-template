//! Persistence for the template's content enrichment: the category, reading
//! outcomes and related links core's content row does not carry.

use std::sync::Arc;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use sqlx::types::Json;
use systemprompt::content::models::ContentLinkMetadata;
use systemprompt::database::DbPool;
use systemprompt::identifiers::ContentId;

/// The enrichment fields of one content item, as written in its frontmatter.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentEnrichment {
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub after_reading_this: Vec<String>,
    #[serde(default)]
    pub related_playbooks: Vec<ContentLinkMetadata>,
    #[serde(default)]
    pub related_code: Vec<ContentLinkMetadata>,
    #[serde(default)]
    pub related_docs: Vec<ContentLinkMetadata>,
}

/// Reads and writes `markdown_content_enrichment`, keyed by core's content id.
#[derive(Debug, Clone)]
pub struct EnrichmentRepository {
    pool: Arc<PgPool>,
    write_pool: Arc<PgPool>,
}

impl EnrichmentRepository {
    #[must_use]
    pub fn new(db: &DbPool) -> Self {
        Self {
            pool: db.pool(),
            write_pool: db.write_pool(),
        }
    }

    pub async fn upsert(
        &self,
        content_id: &ContentId,
        enrichment: &ContentEnrichment,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
        INSERT INTO markdown_content_enrichment (
            content_id, category, after_reading_this,
            related_playbooks, related_code, related_docs, updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (content_id) DO UPDATE SET
            category = EXCLUDED.category,
            after_reading_this = EXCLUDED.after_reading_this,
            related_playbooks = EXCLUDED.related_playbooks,
            related_code = EXCLUDED.related_code,
            related_docs = EXCLUDED.related_docs,
            updated_at = EXCLUDED.updated_at
        "#,
            content_id.as_str(),
            enrichment.category.as_deref(),
            Json(&enrichment.after_reading_this) as _,
            Json(&enrichment.related_playbooks) as _,
            Json(&enrichment.related_code) as _,
            Json(&enrichment.related_docs) as _,
            Utc::now()
        )
        .execute(&*self.write_pool)
        .await?;
        Ok(())
    }

    pub async fn find(
        &self,
        content_id: &ContentId,
    ) -> Result<Option<ContentEnrichment>, sqlx::Error> {
        let row = sqlx::query!(
            r#"
            SELECT category,
                   after_reading_this as "after_reading_this: Json<Vec<String>>",
                   related_playbooks as "related_playbooks: Json<Vec<ContentLinkMetadata>>",
                   related_code as "related_code: Json<Vec<ContentLinkMetadata>>",
                   related_docs as "related_docs: Json<Vec<ContentLinkMetadata>>"
            FROM markdown_content_enrichment
            WHERE content_id = $1
            "#,
            content_id.as_str()
        )
        .fetch_optional(&*self.pool)
        .await?;
        Ok(row.map(|r| ContentEnrichment {
            category: r.category,
            after_reading_this: r.after_reading_this.0,
            related_playbooks: r.related_playbooks.0,
            related_code: r.related_code.0,
            related_docs: r.related_docs.0,
        }))
    }
}
