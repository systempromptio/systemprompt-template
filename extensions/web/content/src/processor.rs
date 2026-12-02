//! The frontmatter processor that records each ingested page's enrichment
//! fields alongside core's own content row.

use async_trait::async_trait;
use serde::Deserialize;
use systemprompt::extension::prelude::{FrontmatterContext, FrontmatterProcessor};
use systemprompt::identifiers::ContentId;
use systemprompt::traits::ProviderError;

use crate::repository::{ContentEnrichment, EnrichmentRepository};

/// Stores each ingested page's enrichment fields as core's ingestion writes
/// the page.
#[derive(Debug, Clone)]
pub struct EnrichmentProcessor {
    repository: EnrichmentRepository,
}

impl EnrichmentProcessor {
    #[must_use]
    pub const fn new(repository: EnrichmentRepository) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl FrontmatterProcessor for EnrichmentProcessor {
    fn processor_id(&self) -> &'static str {
        "web-content-enrichment"
    }

    async fn process_frontmatter(&self, ctx: &FrontmatterContext<'_>) -> Result<(), ProviderError> {
        let enrichment = ContentEnrichment::deserialize(ctx.raw_frontmatter())
            .map_err(|e| ProviderError::Internal(Box::new(e)))?;
        self.repository
            .upsert(&ContentId::new(ctx.content_id()), &enrichment)
            .await
            .map_err(|e| ProviderError::Internal(Box::new(e)))
    }
}
